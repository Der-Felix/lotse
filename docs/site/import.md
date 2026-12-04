# Import from MobaXterm

![The import of MobaXterm sessions](../design/after/5-import.png)

## Import and export

- **From MobaXterm:** Tools, "Import from MobaXterm…" (or the start page)
  reads a `.mxtsessions` file or `MobaXterm.ini`. SSH and RDP sessions are
  taken over with name, folder, host, port, user, command at the start,
  comment, the jump hosts as ProxyJump in the same order, and the SSH
  gateway of an RDP session. Other types and lines that cannot be read are
  left out and named with their line. Passwords, keys and host keys are
  never imported.
- **Between computers:** Tools, "Export Sessions…" writes the chosen
  sessions and folders, with their tunnels and settings, into one readable
  file; "Import Sessions…" reads it again. No passwords and no keys are in
  it, not even the name of a key file.
- Before anything is written, a preview lists the sessions with check boxes;
  a name that exists already is skipped unless you choose to rename or
  replace it. See [the configuration files](configuration.md#import-from-mobaxterm).
- Not there yet: export into the format of MobaXterm.

