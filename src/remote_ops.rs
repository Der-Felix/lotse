// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes of the file browser on the server: delete, new file, rename,
//! permissions. Each is asked for in the browser before it runs here (the
//! rule of CLAUDE.md, decision 281). Runs on the runtime of `crate::io`.
//!
//! The server is not trusted. Deleting never goes into a symbolic link: a
//! folder is entered only where the listing and `lstat` call it a folder
//! and its real path (SFTP realpath, FTP CWD and PWD) is the path itself.
//! FTP servers that list links as folders are caught by the last check.
//! Everything else, links included, is removed as it is. Paths start from
//! the real path of the shown folder.
//!
//! What is not covered: a folder above that is swapped for a link between
//! the check and the removal. SFTP version 3 has no removal relative to an
//! open folder; the check right before each listing keeps the window small.

use lotse_core::remote::{self, Kind};

use crate::i18n::gettext;
use crate::sftp::{Client, Error};

/// Folders below folders: deeper trees are refused, a server can invent
/// them.
const MAX_DEPTH: usize = 64;
/// Entries that one delete or count goes through.
pub const MAX_ENTRIES: u64 = 200_000;

/// Whether to go into `path`: only a folder by listing, by `lstat` now,
/// and by its real path.
async fn enters(client: &Client, path: &[u8], listed: Kind) -> Result<bool, Error> {
    if listed != Kind::Directory {
        return Ok(false);
    }
    if client.lstat(path).await?.kind != Kind::Directory {
        return Ok(false);
    }
    Ok(client.real_path(path).await? == path)
}

/// The shown folder, which the paths start from. It was shown by its real
/// path; if that changed (swapped for a link meanwhile), nothing is done.
pub async fn base(client: &Client, folder: &[u8]) -> Result<Vec<u8>, Error> {
    if client.real_path(folder).await? != folder {
        return Err(changed(folder));
    }
    Ok(folder.to_vec())
}

fn changed(path: &[u8]) -> Error {
    Error::Server(
        gettext("“{name}” changed on the server meanwhile; the delete stopped there.")
            .replace("{name}", &remote::display(path)),
    )
}

/// How many entries are below each of these entries of `base`, all
/// levels, without going into links; 0 for what is no folder.
/// `Error::TooMuch` above `MAX_ENTRIES` in all.
pub async fn count_below(
    client: &Client,
    base: &[u8],
    entries: &[(Vec<u8>, Kind)],
) -> Result<Vec<u64>, Error> {
    let mut total = 0u64;
    let mut counts = Vec::with_capacity(entries.len());
    for (name, listed) in entries {
        let path = remote::join(base, name);
        let mut count = 0u64;
        let mut open = Vec::new();
        if enters(client, &path, *listed).await? {
            open.push((path, 0));
        }
        while let Some((folder, depth)) = open.pop() {
            if depth > MAX_DEPTH {
                return Err(Error::TooMuch);
            }
            for entry in client.list(&folder).await? {
                count += 1;
                total += 1;
                if total > MAX_ENTRIES {
                    return Err(Error::TooMuch);
                }
                if !remote::is_plain_name(&entry.name) {
                    continue;
                }
                let inner = remote::join(&folder, &entry.name);
                if enters(client, &inner, entry.attributes.kind).await? {
                    open.push((inner, depth + 1));
                }
            }
        }
        counts.push(count);
    }
    Ok(counts)
}

/// Deletes a file, a link (as a link) or a folder. `listed` is what the
/// listing said it is. With `deep` a folder goes with everything in it,
/// without it only if it is empty. Returns how many entries went, itself
/// included.
pub async fn delete(client: &Client, path: &[u8], listed: Kind, deep: bool) -> Result<u64, Error> {
    if !enters(client, path, listed).await? {
        client.remove(path).await?;
        return Ok(1);
    }
    if !deep {
        client.remove_dir(path).await?;
        return Ok(1);
    }
    let mut removed = 0u64;
    // Folders whose content is being removed, with their depth; a folder
    // goes once it is empty.
    let mut stack: Vec<(Vec<u8>, bool, usize)> = vec![(path.to_vec(), false, 0)];
    while let Some((folder, emptied, depth)) = stack.pop() {
        if emptied {
            client.remove_dir(&folder).await?;
            removed += 1;
            continue;
        }
        if depth > MAX_DEPTH {
            return Err(Error::TooMuch);
        }
        // Once more right before it is emptied.
        if client.real_path(&folder).await? != folder {
            return Err(changed(&folder));
        }
        stack.push((folder.clone(), true, depth));
        for entry in client.list(&folder).await? {
            // Names of the server are single components; others stay.
            if !remote::is_plain_name(&entry.name) {
                continue;
            }
            let inner = remote::join(&folder, &entry.name);
            if enters(client, &inner, entry.attributes.kind).await? {
                stack.push((inner, false, depth + 1));
            } else {
                client.remove(&inner).await?;
                removed += 1;
            }
            if removed > MAX_ENTRIES {
                return Err(Error::TooMuch);
            }
        }
    }
    Ok(removed)
}

/// Makes an empty file; one that exists is never overwritten.
pub async fn new_file(client: &Client, path: &[u8]) -> Result<(), Error> {
    client
        .upload_new(path, &mut tokio::io::empty(), false, &mut |_| {})
        .await
        .map(|_| ())
}

/// Renames within the folder; an existing name is never overwritten. SFTP
/// refuses that itself; for FTP, where RNTO may replace, it is looked at
/// first.
pub async fn rename(client: &Client, from: &[u8], to: &[u8]) -> Result<(), Error> {
    match client.lstat(to).await {
        Err(Error::NotFound) => {}
        Ok(_) => return Err(Error::Server(gettext("The name is taken."))),
        Err(error) => return Err(error),
    }
    client.rename(from, to).await
}

/// Sets the nine bits of reading, writing and running; the special bits
/// (set-user-ID, set-group-ID, sticky) stay as they are. Not for links,
/// whose permissions would be those of what they point to, and not where
/// the server does not tell the permissions (FTP without them): the
/// special bits would be lost, and the boxes could not show what is set.
pub async fn set_permissions(client: &Client, path: &[u8], bits: u32) -> Result<u32, Error> {
    let found = client.lstat(path).await?;
    if found.kind == Kind::Link {
        return Err(Error::Server(gettext(
            "A link has no permissions of its own.",
        )));
    }
    let Some(now) = found.mode else {
        return Err(Error::Server(unknown_permissions()));
    };
    let mode = (now & 0o7000) | (bits & 0o777);
    client.set_mode(path, mode).await?;
    Ok(mode)
}

pub fn unknown_permissions() -> String {
    gettext(
        "The server does not tell the permissions of this entry, so they cannot be changed here.",
    )
}
