<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# MultiExec

MultiExec sends what you type to several terminals at once: the same
command on five servers, typed once. It is in the toolbar ("MultiExec") and
in the "Tools" menu ("MultiExec: Send Input to Several Terminals…").

## Turning it on

The button asks which terminal tabs take part; at least two. Running SSH,
telnet, serial and local terminals can take part; RDP, VNC, SFTP and FTP
tabs and terminals whose session has ended cannot. From then
on, what you type or paste in one of them goes to all of them, at once.
While it is on,

- an orange band above the tabs says so, with the number and the names of
  the terminals, and has the "Stop MultiExec" button;
- every terminal that takes part has an orange frame and a bar that says
  so, and its tab is orange;
- the MultiExec button of the toolbar stays pressed.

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
