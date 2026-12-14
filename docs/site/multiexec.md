<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# MultiExec

MultiExec sends what you type to several terminals at once: the same
command on five servers, typed once. It is in the toolbar ("MultiExec") and
in the "Tools" menu ("MultiExec: Send Input to Several Terminals…").

## Turning it on

The button asks which terminal tabs take part; at least two. "All open
terminals" at the top ticks all of them at once, or none. Running SSH,
telnet, serial and local terminals can take part; RDP, VNC, SFTP and FTP
tabs and terminals whose session has ended cannot. The "?" at the top
right of the dialog opens this page. From then on, what you type or paste
in one of them goes to all of them, at once. While it is on,

- a band above the tabs says so, with the number and the names of the
  terminals, and has the buttons "Only Here" and "Stop MultiExec";
- every terminal that takes part has a thin orange line around it, and its
  tab an orange edge at the top;
- the MultiExec button of the toolbar stays pressed.

## All at once

At the start the terminals that take part are shown side by side, in
tiles, each with the name of its tab above it. The keyboard is in the tile
of the selected tab; a click in another tile moves it there. Their tabs
stay in the strip: choosing another tab shows that one alone, choosing one
of them shows the tiles again.

Splitting a tab ends the tiles and every split, and MultiExec goes on in
the tabs; when the split ends, the tiles are back.

## Only here, for a while

"Only Here" in the band pauses MultiExec without ending it: what you type
or paste goes only to the terminal you type in, the tiles stay, and the
orange lines are gone while it is pressed. Press it again, and what you
type goes to all of them once more.

## Turning it off

It ends with "Stop MultiExec" or the pressed button, when one of the
terminals that take part is closed or its session ends, and with the
window. It is never stored and never on after a start. A tab that is
opened later does not take part. Typing in a terminal that does not take
part stays there.

## Pasting

Pasting text with a line break asks first and shows the first lines,
because a shell runs every complete line at once. With MultiExec on, the
question says to how many terminals the text goes.

## Limits

- Not passed on: what you do with the mouse in a program, and text that is
  dragged into a terminal.
- Keys are passed on as the first terminal sends them. A program that has
  switched its terminal to another keyboard mode (some full-screen programs
  do, for the arrow keys) may read them differently.
- Text from an input method (dead keys such as `^` and the accents,
  compose, Chinese, Japanese or Korean input) is passed on when it reaches
  the terminal that has the keyboard. This was tested only with stand-ins;
  compare the terminals once before you rely on it.
