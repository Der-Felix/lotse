<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Guides

Ten tasks from start to end. The names in bold are those of the program;
the reference pages say more about each part.

## The first SSH session

1. Click **Session** in the toolbar. The dialog for a new session opens
   with the kind **SSH** chosen.
2. Type the **Host**, for example `web1.example.com`. Tick **Specify user**
   and type the user if it is not the one of this computer. Leave **Port**
   empty for 22.
3. In the tab **Bookmark**, give the session a **Name** (one word, it is
   the alias of ssh) and, if you like, a **Folder** of the tree.
4. Click **OK**.

![The dialog for a new SSH session, filled in](pictures/guide-session.png)

The first time, Lotse asks to add one line to `~/.ssh/config` so that ssh
reads the sessions of Lotse (**Change the SSH Configuration?**). It shows
the line and where a copy of the file goes (if there is a file yet);
nothing is written before **Add Line**. The session is stored as a host of
ssh in `~/.ssh/lotse_config.d/`, so `ssh web1` in any terminal works too.

A double click on the session in the tree opens it in a tab. A host key
that ssh does not know yet is asked about in the terminal, by ssh itself.
Once the connection stands, the sidebar shows the files of the server in
the tab **Sftp**, over the same connection.

More: [the session dialog](session-types.md#the-new-session-dialog),
[the one change to ~/.ssh/config](session-types.md#the-one-change-to-sshconfig).

## A server behind jump hosts

The server is reached only through one or more hosts in between.

1. Open the session (**Session**, or **Edit…** in the menu of a session in
   the tree) and go to the tab **Network**.
2. Under **Jump hosts, in order**, type the first host, with port and user
   if they differ, and click **Add**. Instead of a host you can choose an
   SSH session of the tree in the list in front of the fields.
3. Add the next ones in the order ssh goes through them. **Move up**,
   **Move down** and **Remove** change the list.
4. Click **OK**.

![The tab Network with two jump hosts](pictures/guide-jump-hosts.png)

The list is stored as `ProxyJump` with commas, as ssh reads it. The notice
in the terminal and the status bar show the way in order; if it breaks,
the message names the station where it broke, as far as the messages of
ssh tell it. The file browser and the tunnels of the session take the same
way.

More: [jump hosts](tunnels.md#jump-hosts).

## RDP behind an SSH gateway

A Windows desktop that is reached only through an SSH host.

1. Click **Session** and choose the kind **RDP**. Type the **Host** of the
   desktop as the gateway reaches it, and the user.
2. In the tab **Network**, add the gateway under **SSH gateway, in
   order**: a host, or an SSH session of the tree. Several stations are
   gone through in order.
3. Click **OK** and open the session.

![An RDP session with an SSH gateway](pictures/guide-rdp-gateway.png)

The tab first logs in to the gateway in a small terminal of its own, which
asks for a password or a new host key where a station needs one. Then Lotse
forwards a free port of this computer to the desktop and connects there;
the status bar says "Through" and the way. The password of the desktop is
asked each time and not stored, and the certificate of the desktop is kept
under its own name.

More: [desktops behind an SSH gateway](tunnels.md#desktops-behind-an-ssh-gateway).

## A database over a local tunnel

The database `db-01:5432` is reached only from the server `reports`; a
program on this computer should reach it as if it ran here.

1. Click **Tunneling** in the toolbar, then **New Tunnel…**. (The picture
   shows the same editor for a saved tunnel.)
2. Choose **Local (-L)**. Type **Local port** `5432`, choose the **SSH
   session** `reports`, and type **Target host** `db-01` and **Target
   port** `5432`. The target is named as the server reaches it.
3. Give it a **Name**, for example `Database`, and click **Save**.
4. In the list, click **Start**. The dot turns green once the tunnel runs.

![The tunnel editor with a local tunnel](pictures/guide-tunnel-database.png)

The drawing at the top shows the way: this computer, the server, the
target. Below the fields the editor shows the option of ssh, which **Copy**
puts on the clipboard, and how the tunnel is used: here, connect the
program to `localhost:5432`. The tunnel runs without a terminal tab, over
the shared connection of the session, and ends with Lotse. If ssh needs a
password or a passphrase, Lotse asks for it.

![The overview of the tunnels](pictures/guide-tunnels.png)

**Start with Lotse** in the list starts it every time Lotse starts. The
editor notes a port below 1024, and a port of this computer that another
program holds already, with that program where the system tells it.

More: [tunnels](tunnels.md#tunnels).

## A SOCKS proxy for the browser

The pages of an internal network should open in the browser of this
computer, through a server that reaches them.

1. **Tunneling**, **New Tunnel…**, then **Dynamic/SOCKS (-D)**.
2. **Local port** `1080`, the **SSH session** of the server, a **Name**,
   **Save**, and **Start** in the list.

![The tunnel editor with a SOCKS proxy](pictures/guide-tunnel-socks.png)

In Firefox: Settings, "Network Settings", "Manual proxy configuration",
"SOCKS Host" `localhost`, port `1080`, "SOCKS v5", and tick "Proxy DNS when
using SOCKS v5" so that the names are looked up by the server as well. On
the command line: `curl --socks5-hostname localhost:1080 http://intranet/`.

The proxy listens only on this computer. **Listen on all addresses** lets
other computers of the network use it too; only do that in a network you
trust.

## Editing a file of the server

1. Open an SSH session. The tab **Sftp** of the sidebar shows the files of
   the server.
2. Double-click a file. Lotse downloads it into a private folder and opens
   it with the program of the desktop for its type (a text file in the
   editor).
3. Change it and save it in that program. Lotse asks **Upload the changed
   file?**.
4. **Upload** writes it back to the server, through a temporary file;
   **Not Now** leaves the server as it is.

![The question before a changed file is written back](pictures/guide-write-back.png)

Nothing is written back without that answer. If the file on the server
changed since it was opened, the question says so. The local copies are
removed when the tab closes and when Lotse ends.

More: [opening a file](file-browser.md#opening-a-file).

## The same command on several servers

1. Open a terminal tab for each server.
2. Click **MultiExec** in the toolbar. Tick the terminals that take part,
   at least two, or **All open terminals**, and click **Start MultiExec**.
3. They are shown side by side. Type in one of them: it goes to all of
   them at once. The band above the tabs and a thin orange line show
   which ones take part; "Only Here" in the band sends to the terminal
   you type in alone, for a while.
4. **Stop MultiExec** in the band, or the button in the toolbar, ends it.

![The choice of terminals for MultiExec](pictures/guide-multiexec.png)

Pasting several lines asks first and says to how many terminals the text
goes. MultiExec also ends when one of the terminals closes.

More: [MultiExec](multiexec.md).

## Moving from MobaXterm

1. Take the sessions of MobaXterm along: a `.mxtsessions` file that
   MobaXterm exported, or its `MobaXterm.ini`.
2. In Lotse, click **Import from MobaXterm…** on the start page (or in the
   menu **Tools**) and choose the file.
3. The preview lists the sessions with check boxes. Untick what you do not
   want; a name that exists already is skipped unless you choose to rename
   or replace it.
4. Click **Import**.

![The preview of an import](../design/after/5-import.png)

SSH and RDP sessions come over with folder, host, port, user, command,
comment, jump hosts and the SSH gateway of RDP. Passwords, keys and host
keys never do; ssh asks for a new host key once. Lines that cannot be read
are named in the report.

More: [import from MobaXterm](import.md).

## Passing sessions on

1. In the menu **Tools**, click **Export Sessions…**.
2. Choose the **Format**: **Lotse (TOML)** for another Lotse, **HTML** for
   a page that a browser shows (with links that start the sessions in
   MobaXterm), or **MobaXterm (.mxtsessions)**.
3. Tick the folders and sessions. **Include hosts of ~/.ssh/config** takes
   simple hosts of your ssh configuration along.
4. Click **Export…** and choose where the file goes.

![The export of sessions](pictures/guide-export.png)

The file has no passwords and no keys, not even the name of a key file. On
the other computer, **Import Sessions…** reads the TOML file and the HTML
page again; the same preview as for an import from MobaXterm comes first.

More: [import and export](import.md#import-and-export).

## Editing a host of ~/.ssh/config

Hosts that you wrote into `~/.ssh/config` yourself can be changed in Lotse
without the rest of the file moving.

1. Show them in the tree: **Show hosts from ~/.ssh/config** (in the
   settings, or the button of an empty tree).
2. **Edit…** in the menu of the host opens the session dialog with what
   its block says.
3. Change what you want, for example the **Port**, and click **OK**.
4. Lotse shows the lines before and after (**Change the SSH
   Configuration?**). **Write** writes them; **Cancel** writes nothing.

![The question before a host of ~/.ssh/config is changed](pictures/guide-ssh-config.png)

Only the lines of the options you changed are written; indents, comments
and every other line stay as they are. The first change of a file in a
run of Lotse makes a copy of it beside it (`.config.lotse-backup-DATE` for
`~/.ssh/config`, `.NAME.lotse-backup-DATE` for an included file of yours
below `~/.ssh` named NAME); the last five copies are kept. If the file was changed by
something else meanwhile, Lotse reads it again and asks again. Some blocks
are shown but not changed, for example one with a pattern or several
names, or one inside `Match`; so is an option that is set twice.
Symbol, comment and folder of such a host are kept in Lotse's own files,
never in `~/.ssh/config`. **Edit hosts of ~/.ssh/config** in the settings
switches the editing off.

More: [editing hosts of ~/.ssh/config](session-types.md#editing-hosts-of-sshconfig).
