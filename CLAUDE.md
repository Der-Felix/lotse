<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Lotse

Nativer Remote-Client fuer Linux, macOS und Windows: SSH-Terminal, integrierter
SFTP-Browser, RDP.
Vorbild im Bedienkonzept ist MobaXterm. Lizenz: GPL-3.0-or-later.

## Bezeichner
- Paket und Binary: lotse
- App-ID: io.github.der_felix.lotse
- Konfiguration: ~/.config/lotse/ (rdp.d/ fuer RDP-Profile, sessions.toml fuer den Session-Baum)
- Eigene SSH-Config: ~/.ssh/lotse_config.d/
- RDP-Worker: gleiche Binary, Aufruf `lotse --rdp-worker`

## Plattformen
- Ziel: Linux, macOS und Windows. Linux bleibt Leitplattform, Debian main bleibt
  Ziel, GTK4 bleibt die Oberflaeche auf allen drei Systemen.

## Nicht-Ziele
Kein Flatpak, keine Datenbank, kein X11-Server,
kein Zero-Copy/DMA-BUF (erst wenn eine Messung es rechtfertigt).

## Entwicklungsumgebung
- Debian 13 (trixie), GNOME unter Wayland, auf der Dev-VM
- Rust NUR aus Debian: rustc/cargo 1.85.1. Kein rustup, kein nightly.
  Ausnahme: rustup ist in der CI fuer macOS und Windows erlaubt, nur dort (kein nightly).
  Ausnahme Windows-Port: auf dem Windows-Rechner des Nutzers rustup mit genau
  1.85.1-x86_64-pc-windows-gnu und MSYS2 UCRT64 (GTK, libadwaita, FreeRDP,
  libvncclient, gcc); Umgebung aus ~/.cache/lotse-nightly/windows-env.ps1.
  Ausnahme macOS-Port: auf dem Mac des Nutzers rustup mit genau 1.85.1 und
  Homebrew (GTK, libadwaita, VTE, FreeRDP, libvncclient); Homebrew-Pakete
  installiert der Nutzer. Anleitung und Stand: docs/MACOS.md, Branch macos.
  Auf dem Windows-Rechner zusaetzlich das Ziel aarch64-apple-darwin, nur zum
  Pruefen (cargo clippy), nicht zum Bauen.
- Verteilung: Windows ueber den Microsoft Store (MSIX) und als .exe auf GitHub;
  macOS zuerst als .dmg auf GitHub (Apple Silicon); der App Store ist
  zurueckgestellt (DECISIONS 418).
  Die CI ist auf Rust 1.85 festgelegt.
- GTK 4.18.6, libadwaita 1.7.6, VTE 0.80.1 (GTK4), FreeRDP 3.15.0, libsecret 0.21.7
- RDP-Testziel: ein Windows-RDS-Server mit NLA im eigenen Netz (hier 192.0.2.10 Port 3389 genannt)
- Remote: ein privates Gitea (Adresse als Parameter der Skripte), Branch main; oeffentlich: https://github.com/Der-Felix/lotse

## Abhaengigkeiten
- Nur Crates, die mit rustc 1.85 bauen. Versionen per `cargo build` pruefen, nicht raten.
- Feature-Flags hoechstens: gtk4 v4_18, libadwaita v1_7, vte4 v0_80.
- Crates bevorzugen, die in Debian paketiert sind (spaeter Aufnahme in Debian main).
- trixie-Paket wird mit `cargo vendor` gebaut, forky/sid gegen System-Crates.
- Neue Abhaengigkeiten vorher nennen und begruenden.

## Architektur (beschlossen, gilt fuer Linux)
Fuer macOS und Windows sind die Entsprechungen noch offen (docs/PORTING.md). Auf allen
drei Systemen gelten unveraendert: die Regeln zu ~/.ssh/config, "GTK-Main-Thread
blockiert nie auf I/O", je RDP-Verbindung ein eigener Worker-Prozess, Secrets nur im
Passwortspeicher des Systems und nie im Klartext, RDP-Zertifikate per TOFU,
Konfiguration nur in Plaintext (TOML), die Regel fuer Aenderungen auf dem Server (siehe SFTP).
"KEIN russh" gilt auf allen drei Systemen. Windows nimmt sein eigenes OpenSSH
ohne ControlMaster: Tab, SFTP-Browser und Tunnel melden sich dort je fuer sich
an (beschlossen 2026-12-07, DECISIONS 317). Eigenes Terminal auf Windows mit
ConPTY und alacritty_terminal; neue Abhaengigkeiten nur fuer Windows:
alacritty_terminal, windows-sys. macOS (DECISIONS 418): VTE wie unter Linux,
Passwoerter im Schluesselbund ueber security-framework (nur fuer macOS).
- GUI: GTK4 + minimal libadwaita (AdwTabView, Dark-Mode), kompaktes CSS.
  Layout: linke Seitenleiste (Session-Baum / SFTP-Browser umschaltbar),
  Quick-Connect-Leiste oben, Tabs, Split-Views per GtkPaned.
- SSH: System-`ssh` im VTE-PTY mit ControlMaster/ControlPath. KEIN russh.
  ~/.ssh/config wird nicht veraendert, mit zwei Ausnahmen:
  1. genau eine Include-Zeile ganz oben fuer ~/.ssh/lotse_config.d/, mit Sicherung
     vorher. Beim ersten Mal bestaetigt der Nutzer das in einem Dialog, der die Zeile
     und den Pfad der Sicherung zeigt. "Nur in Lotse" lehnt sie ab (settings.toml
     `ssh_config_include = false`): dann bleibt ~/.ssh/config unberuehrt, und jedes
     ssh von Lotse liest ~/.config/lotse/ssh_config per -F (DECISIONS 359).
  2. Bearbeiten und Loeschen einfacher Host-Bloecke (ein Name, kein Muster, nicht in
     Match, in ~/.ssh/config oder einer eingebundenen Datei des Nutzers unter ~/.ssh,
     nicht lotse_config.d) im Session-Dialog (DECISIONS 291). Geschrieben werden nur
     die im Dialog geaenderten Optionen, jede in ihrer Zeile; alles andere bleibt Byte
     fuer Byte. Vor jedem Schreiben eine Rueckfrage mit Vorher/Nachher; Sicherung
     einmal je Programmlauf und Datei, die letzten fuenf bleiben. Zwischendatei und
     Umbenennen, Rechte bleiben, bei Symlink das Ziel. Datei seit dem Einlesen
     geaendert: neu einlesen und erneut fragen. Abschaltbar ueber settings.toml
     `edit_ssh_config` (ab Werk true). Symbol, Kommentar, Aussehen, Ordner dieser
     Hosts nur in sessions.toml, nie in ~/.ssh/config.
- SFTP: russh-sftp ueber `ssh -S <socket> -s sftp` als Stdio-Transport,
  asynchron auf eigener Tokio-Runtime. Jede Aktion, die auf dem Server etwas
  aendert oder loescht, braucht eine ausdrueckliche Bestaetigung und laeuft, wo
  moeglich, ueber Zwischendatei und Umbenennen.
  Follow Folder ueber OSC 7, mit manuellem Sync-Knopf als Fallback.
- GTK-Main-Thread blockiert nie auf I/O.
- RDP: libfreerdp3 ueber schlankes C-FFI, je Verbindung ein eigener Worker-Prozess.
  IPC ueber socketpair(AF_UNIX, SOCK_SEQPACKET), Bildpuffer als memfd per SCM_RIGHTS.
- Secrets nur ueber libsecret, nie im Klartext. RDP-Zertifikate per TOFU.
- Konfiguration nur in Plaintext (TOML).

## Bekannte Fallstricke
- memfd legt der Hauptprozess an und versiegelt es (F_SEAL_SHRINK), sonst
  kann ein abstuerzender Worker den Hauptprozess per SIGBUS mitreissen.
- PR_SET_PDEATHSIG haengt am erzeugenden Thread: Worker vom Main-Thread starten,
  zusaetzlich EOF auf dem Socket als Signal auswerten.
- SOCK_SEQPACKET-Nachrichten sind groessenbegrenzt: grosse Daten (Clipboard-Bilder)
  per memfd uebergeben.
- GdkMemoryTexture ist unveraenderlich: Dirty Rects ueber
  GdkMemoryTextureBuilder (update-texture/update-region), kein Schreiben in
  Puffer, die GTK noch haelt.
- OSC 7 sendet die Remote-Shell nur mit Shell-Integration.

## Meilensteine
1. GTK4-Shell, SSH, SFTP-Browser, Session-Baum, debian/ und .deb-Build von Anfang an.
2. RDP-Worker mit CPU-Pfad, NLA, dynamischer Aufloesung, Eingabe, Text-Clipboard.
3. Hardware-Decode, Bild-Clipboard, APT-Repo, danach ITP fuer Debian main.

## Arbeitsregeln
- Bei offenen Fragen erst fragen, nicht annehmen und losbauen.
- Vor groesseren Schritten einen Plan zeigen und auf Freigabe warten.
- Code, Kommentare, Commit-Messages und UI-Quelltexte auf Englisch (gettext),
  deutsche Uebersetzung in po/de.po. Die oeffentlichen Dokumente bleiben
  englisch.
- Sprache: Antworten und Berichte an mich immer auf Deutsch, auch nach einer
  Verdichtung der Sitzung.
- Vor jedem Commit: cargo fmt, cargo clippy -- -D warnings, cargo build.
- Kleine Commits. Kein git push ohne Rueckfrage.
- Kein sudo/apt selbst ausfuehren: fehlende Pakete nennen, ich installiere sie.
- In Skripten und Terminal-Ausgaben keine Box-Zeichen, Rahmen immer mit ######.
- Ehrlich sagen, was nicht getestet werden konnte (z. B. GUI ohne Display).
- Aufraeumen: Geloescht wird nur, was in der laufenden Runde selbst angelegt
  wurde, ueber eine ausdrueckliche Liste von Pfaden. Vor jedem Loeschen mit
  Platzhalter (*, ?) die Treffer erst ausgeben und pruefen; passt ein Treffer
  nicht zur Absicht, nicht loeschen. Ausserhalb von ~/.cache/lotse-nightly und
  dem Repo wird nie geloescht. Ausnahme: Lotses eigene Ordner in /tmp darf die
  Entwicklung selbst loeschen, das sind genau /tmp/lotse-ui.*,
  /tmp/lotse-st-browser-*, /tmp/lotse-ftp-*, /tmp/lotse-unit-* (Ordner der
  Unit-Tests), die Ordner der Unit-Tests von vor 1.4.0 (/tmp/lotse-NAME-PID mit
  einer Zahl am Ende, etwa lotse-edit-nocopy-*, lotse-keygen-*, lotse-place-*,
  lotse-sess-open-*, lotse-st-transfer-*), die Ordner /tmp/xvfb-run.* des eigenen
  Benutzers, solange kein Xvfb laeuft, und das eigene scratchpad-Verzeichnis
  unter /tmp/claude-1000/. Auch dort die Treffer vorher ausgeben, und nichts
  loeschen, solange ein Testlauf aktiv ist. Schreibgeschuetzte Unterordner
  vorher mit chmod -R u+w freigeben.
- Proben: Vor einer Probe, die Quelldateien veraendert, den Arbeitsstand sichern
  (Zwischencommit auf dem Arbeitsbranch oder Kopie). git checkout, git restore,
  git reset --hard und git clean nie auf nicht committete Arbeit anwenden.
- Korrekturen: Eine Korrektur gilt erst als erledigt, wenn sie im Code
  nachgewiesen ist: nach dem Anwenden die Stelle ansehen oder den zugehoerigen
  Test laufen lassen, erst dann melden und in DECISIONS eintragen. Schlaegt ein
  Befehl in einer Kette fehl, wird das als Fehler behandelt und nicht uebergangen.
- Bauen: Gebaut wird nie in /tmp, auch nicht von Reviewern. Bauverzeichnisse
  liegen unter ~/.cache/lotse-nightly.
- Vor jedem vollen Testlauf den freien Platz in /tmp pruefen; unter 1 GB erst
  aufraeumen.
