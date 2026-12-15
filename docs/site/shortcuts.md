<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Keyboard shortcuts

All shortcuts but F1 and Ctrl+F use Ctrl+Shift, some with Alt as well, so
that the other keys stay with the programs in the terminal. "Help", "Keyboard Shortcuts" lists those of the
window in the program; the keys of the tab strip and of the terminal below
are only here.

| Keys | Action |
|---|---|
| F1 | Open the documentation (in a terminal, RDP or VNC tab the key goes to the program there) |
| Ctrl+Shift+T | New local terminal tab |
| Ctrl+Shift+W | Close the tab |
| Ctrl+Shift+C / Ctrl+Shift+V | Copy / paste in a terminal tab |
| Ctrl+Shift+F | Find in the output of a terminal tab |
| Ctrl+F | Filter the session tree, while the keyboard is not in a tab (in a terminal, RDP or VNC tab the key goes to the program there) |
| Ctrl+Shift+Page Down / Page Up | Next / previous tab |
| Ctrl+Shift+L | Go to the quick connect entry |
| Ctrl+Shift+O | Go to the next pane of a split tab |
| Ctrl+Shift+F6 | Put the keyboard on the tab strip |
| Ctrl+Shift+B | Show or hide the sidebar |
| Ctrl+Shift+R | Read sessions, profiles, settings, own colors and saved tunnels again |
| Ctrl+Shift+E | Split the view side by side |
| Ctrl+Shift+D | Split the view one above the other |
| Ctrl+Alt+Shift+E | Open the session of the tab once more, side by side |
| Ctrl+Alt+Shift+D | Open the session of the tab once more, one above the other |

## Changing the shortcuts

Every shortcut of this table but F1 can be given other keys in
`~/.config/lotse/settings.toml`, in a table `[shortcuts]`: the name of the
shortcut and its keys as GTK writes them, or `""` for none.

    [shortcuts]
    new-tab = "<Ctrl>t"
    next-tab = "<Ctrl>Tab"
    previous-tab = "<Ctrl><Shift>Tab"
    split-horizontal = "<Ctrl>parenleft"
    split-vertical = "<Ctrl>parenright"

The names are `new-tab`, `close-tab`, `copy`, `paste`, `find`, `next-tab`,
`previous-tab`, `quick-connect`, `other-pane`, `focus-tabs`,
`toggle-sidebar`, `reload-sessions`, `split-horizontal`, `split-vertical`,
`split-same-horizontal` and `split-same-vertical`. Keys without Shift are taken before the program in a tab
sees them: with `new-tab = "<Ctrl>t"`, Ctrl+T no longer reaches bash or a
Windows server. A name or keys that cannot be used are reported below the
session tree, and that shortcut keeps its keys. "Keyboard Shortcuts" in
"Help" shows the keys in use and the name of each shortcut. Its button
"Change in settings.toml…" opens the file; where it has no table
`[shortcuts]` yet, one is added at its end with every shortcut as a
comment, by its name and with its keys:

    [shortcuts]
    # new-tab = "<Ctrl><Shift>t"
    # close-tab = "<Ctrl><Shift>w"

Take the `#` from a line and change its keys; "Read Sessions and Settings
Again" in Tools (Ctrl+Shift+R) reads them again.

On the tab strip (after Ctrl+Shift+F6):

| Keys | Action |
|---|---|
| Left, Right, Home, End | Walk along the tabs |
| Enter or Space | Select the tab and go into it |
| Escape | Go back into the selected tab |
| Delete | Close the tab |
| Ctrl+Shift+Left, Right, Home, End | Move the tab itself |

A click with the middle mouse button on a tab closes it, as its close
button does.

In the session tree:

| Keys | Action |
|---|---|
| Ctrl+click, Shift+click | Select several sessions |
| Enter | Open the selected sessions |
| F2 | Rename the selected folder; for a session, open "Edit" on its name |
| Delete | Delete the selected sessions and folders (after a question) |
| Ctrl+C, then Ctrl+V | Copy the selected sessions, as "Duplicate" does |
| Ctrl+A | Select all sessions and folders |
| Menu, Shift+F10 | Open the menu of the selection |
| Letters | Type into the filter above the tree |

There is no shortcut for the tab Sftp, the tunnel dialog or the "New session"
dialog.
