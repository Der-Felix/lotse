// SPDX-License-Identifier: GPL-3.0-or-later
//! The telnet protocol, as far as a terminal needs it: what the server sends
//! is divided into text and commands, and the commands are answered. Lotse
//! agrees to the server echoing and to the two options that go with it, says
//! what terminal it is when asked, and refuses everything else.

const IAC: u8 = 255;
const DONT: u8 = 254;
const DO: u8 = 253;
const WONT: u8 = 252;
const WILL: u8 = 251;
const SB: u8 = 250;
const SE: u8 = 240;

const BINARY: u8 = 0;
const ECHO: u8 = 1;
const SUPPRESS_GO_AHEAD: u8 = 3;
const TERMINAL_TYPE: u8 = 24;
/// In a subnegotiation of the terminal type.
const IS: u8 = 0;
const SEND: u8 = 1;
/// Longer subnegotiations are cut off; a server may send anything.
const MAX_SUB: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Text,
    Command,
    /// After WILL, WONT, DO or DONT.
    Option(u8),
    Sub,
    /// After IAC inside a subnegotiation.
    SubCommand,
}

/// What a piece of the server's output means.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    /// For the terminal.
    pub text: Vec<u8>,
    /// For the server.
    pub answer: Vec<u8>,
}

/// Follows the stream from the server. Commands may be split over pieces.
#[derive(Debug)]
pub struct Telnet {
    state: State,
    sub: Vec<u8>,
    /// The name of the terminal, for a server that asks.
    terminal: Vec<u8>,
    /// The server echoes what it gets: every key goes to it at once.
    echo: bool,
    /// What was answered already, so that no answer starts an exchange
    /// without end: bits for "the server does", "we do" and for what was
    /// refused, per option.
    agreed: [u8; 256],
}

impl Telnet {
    /// `terminal` is what `$TERM` says; only plain names are passed on.
    pub fn new(terminal: &str) -> Self {
        let plain = |c: char| c.is_ascii_alphanumeric() || "-_.+".contains(c);
        let terminal =
            if !terminal.is_empty() && terminal.len() <= 40 && terminal.chars().all(plain) {
                terminal
            } else {
                "unknown"
            };
        Self {
            state: State::Text,
            sub: Vec::new(),
            terminal: terminal.to_ascii_uppercase().into_bytes(),
            echo: false,
            agreed: [0; 256],
        }
    }

    /// Whether the server echoes. Then the keys are sent as they are typed;
    /// else lines are sent, which the terminal shows by itself.
    pub fn server_echoes(&self) -> bool {
        self.echo
    }

    pub fn receive(&mut self, bytes: &[u8]) -> Parsed {
        let mut out = Parsed::default();
        for &byte in bytes {
            self.state = match (self.state, byte) {
                (State::Text, IAC) => State::Command,
                (State::Text, _) => {
                    out.text.push(byte);
                    State::Text
                }
                (State::Command, IAC) => {
                    out.text.push(IAC);
                    State::Text
                }
                (State::Command, WILL | WONT | DO | DONT) => State::Option(byte),
                (State::Command, SB) => {
                    self.sub.clear();
                    State::Sub
                }
                // Go ahead, no operation and the like: nothing to do.
                (State::Command, _) => State::Text,
                (State::Option(verb), option) => {
                    self.negotiate(verb, option, &mut out.answer);
                    State::Text
                }
                (State::Sub, IAC) => State::SubCommand,
                (State::Sub, _) => {
                    if self.sub.len() < MAX_SUB {
                        self.sub.push(byte);
                    }
                    State::Sub
                }
                (State::SubCommand, SE) => {
                    self.subnegotiation(&mut out.answer);
                    State::Text
                }
                (State::SubCommand, IAC) => {
                    if self.sub.len() < MAX_SUB {
                        self.sub.push(IAC);
                    }
                    State::Sub
                }
                // Not a proper end; the command after IAC is dropped with it.
                (State::SubCommand, _) => State::Text,
            };
        }
        out
    }

    fn negotiate(&mut self, verb: u8, option: u8, answer: &mut Vec<u8>) {
        // What the server offers to do, and what it asks us to do.
        let (theirs, wanted) = match verb {
            WILL => (true, true),
            WONT => (true, false),
            DO => (false, true),
            _ => (false, false),
        };
        let accepted = wanted
            && if theirs {
                matches!(option, ECHO | SUPPRESS_GO_AHEAD)
            } else {
                matches!(option, SUPPRESS_GO_AHEAD | TERMINAL_TYPE)
            };
        if theirs && option == ECHO {
            self.echo = accepted;
        }
        let bit = if theirs { 1 } else { 2 };
        // That a request was refused, so that it is refused once only.
        let refused = bit << 2;
        let state = &mut self.agreed[usize::from(option)];
        let was = *state & bit != 0;
        if !wanted {
            *state &= !refused;
        }
        // A refusal of something that is not on needs no answer, nor does the
        // confirmation of what is on already, nor a request that was refused
        // before.
        if was == accepted && (accepted || !wanted || *state & refused != 0) {
            return;
        }
        if accepted {
            *state |= bit;
        } else {
            *state &= !bit;
            if wanted {
                *state |= refused;
            }
        }
        let reply = match (theirs, accepted) {
            (true, true) => DO,
            (true, false) => DONT,
            (false, true) => WILL,
            (false, false) => WONT,
        };
        answer.extend([IAC, reply, option]);
    }

    fn subnegotiation(&mut self, answer: &mut Vec<u8>) {
        if self.sub == [TERMINAL_TYPE, SEND] && self.agreed[usize::from(TERMINAL_TYPE)] & 2 != 0 {
            answer.extend([IAC, SB, TERMINAL_TYPE, IS]);
            answer.extend(&self.terminal);
            answer.extend([IAC, SE]);
        }
        self.sub.clear();
    }

    /// What the user typed, as it goes to the server: a byte 255 is doubled,
    /// and the end of a line is sent as the protocol wants it.
    pub fn send(&self, typed: &[u8]) -> Vec<u8> {
        let binary = self.agreed[usize::from(BINARY)] & 2 != 0;
        let mut out = Vec::with_capacity(typed.len() + 2);
        for &byte in typed {
            match byte {
                IAC => out.extend([IAC, IAC]),
                // A line typed without echo of the server ends with a line
                // feed; the keys of a terminal send a carriage return.
                b'\n' if !self.echo => out.extend(b"\r\n"),
                b'\r' if !binary => out.extend(b"\r\0"),
                _ => out.push(byte),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &[u8], answer: &[u8]) -> Parsed {
        Parsed {
            text: text.to_vec(),
            answer: answer.to_vec(),
        }
    }

    #[test]
    fn text_and_commands_are_told_apart() {
        let mut telnet = Telnet::new("xterm-256color");
        assert_eq!(telnet.receive(b"login: "), parsed(b"login: ", b""));
        // A doubled 255 is one byte of text; "go ahead" is nothing.
        assert_eq!(
            telnet.receive(&[b'a', IAC, IAC, b'b', IAC, 249, b'c']),
            parsed(&[b'a', IAC, b'b', b'c'], b"")
        );
        // Split over three pieces.
        assert_eq!(telnet.receive(&[b'x', IAC]), parsed(b"x", b""));
        assert_eq!(telnet.receive(&[WILL]), parsed(b"", b""));
        assert_eq!(
            telnet.receive(&[ECHO, b'y']),
            parsed(b"y", &[IAC, DO, ECHO])
        );
        assert!(telnet.server_echoes());
    }

    #[test]
    fn only_what_a_terminal_needs_is_agreed_to() {
        let mut telnet = Telnet::new("xterm");
        assert!(!telnet.server_echoes());
        let all = telnet.receive(&[
            IAC,
            WILL,
            ECHO,
            IAC,
            WILL,
            SUPPRESS_GO_AHEAD,
            IAC,
            DO,
            SUPPRESS_GO_AHEAD,
            IAC,
            DO,
            TERMINAL_TYPE,
            IAC,
            DO,
            31,
            IAC,
            WILL,
            5,
            IAC,
            DO,
            35,
            IAC,
            DO,
            39,
        ]);
        let expected = [
            IAC,
            DO,
            ECHO,
            IAC,
            DO,
            SUPPRESS_GO_AHEAD,
            IAC,
            WILL,
            SUPPRESS_GO_AHEAD,
            IAC,
            WILL,
            TERMINAL_TYPE,
            IAC,
            WONT,
            31,
            IAC,
            DONT,
            5,
            IAC,
            WONT,
            35,
            IAC,
            WONT,
            39,
        ];
        assert_eq!(all, parsed(b"", &expected));
        // Said once: a server that repeats itself gets no second answer, and
        // a refusal is not answered by a refusal.
        let again = telnet.receive(&[IAC, WILL, ECHO, IAC, DO, 31, IAC, WONT, 5, IAC, DONT, 31]);
        assert_eq!(again, parsed(b"", b""));
        // The server takes the echo back.
        assert_eq!(
            telnet.receive(&[IAC, WONT, ECHO]),
            parsed(b"", &[IAC, DONT, ECHO])
        );
        assert!(!telnet.server_echoes());
    }

    #[test]
    fn the_terminal_type_is_told_when_asked_and_agreed() {
        let ask = [IAC, SB, TERMINAL_TYPE, SEND, IAC, SE];
        let mut telnet = Telnet::new("xterm-256color");
        // Not before it was agreed to.
        assert_eq!(telnet.receive(&ask), parsed(b"", b""));
        telnet.receive(&[IAC, DO, TERMINAL_TYPE]);
        let mut expected = vec![IAC, SB, TERMINAL_TYPE, IS];
        expected.extend(b"XTERM-256COLOR");
        expected.extend([IAC, SE]);
        assert_eq!(telnet.receive(&ask), parsed(b"", &expected));
        // A name that is none is not passed on.
        let mut telnet = Telnet::new("bad name\u{1b}[");
        telnet.receive(&[IAC, DO, TERMINAL_TYPE]);
        let answer = telnet.receive(&ask).answer;
        assert_eq!(&answer[4..answer.len() - 2], b"UNKNOWN");
        // Other subnegotiations, long ones and broken ones are dropped.
        let mut long = vec![IAC, SB, 31];
        long.extend(vec![7; 10_000]);
        long.extend([IAC, IAC, 9, IAC, SE, b'o', b'k']);
        assert_eq!(telnet.receive(&long), parsed(b"ok", b""));
        assert_eq!(
            telnet.receive(&[IAC, SB, TERMINAL_TYPE, SEND, IAC, b'q', b'z']),
            parsed(b"z", b"")
        );
    }

    #[test]
    fn typed_bytes_are_sent_as_the_protocol_wants() {
        let mut telnet = Telnet::new("xterm");
        // Without echo of the server a line was typed.
        assert_eq!(telnet.send(b"ls\n"), b"ls\r\n");
        assert_eq!(telnet.send(&[b'a', IAC, b'b']), [b'a', IAC, IAC, b'b']);
        telnet.receive(&[IAC, WILL, ECHO]);
        // With it, keys: Enter is a carriage return.
        assert_eq!(telnet.send(b"ls\r"), b"ls\r\0");
        assert_eq!(telnet.send(b"\n"), b"\n");
    }
}
