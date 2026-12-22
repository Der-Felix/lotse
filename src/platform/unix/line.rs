// SPDX-License-Identifier: GPL-3.0-or-later
//! Telnet and serial sessions: Lotse itself is the program that runs in the
//! terminal, started as `lotse --telnet HOST PORT` or `lotse --serial ...`.
//! It passes bytes between the terminal and the other side. The lines are
//! set with stty, which every system of this kind has.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::os::unix::fs::OpenOptionsExt;
use std::process::{Command, ExitCode, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use lotse_core::plain::{Flow, Parity, Plain, Serial};
use lotse_core::telnet::Telnet;

use crate::i18n::gettext;
use crate::platform::system::process::STTY_DEVICE;

pub const TELNET_ARG: &str = "--telnet";
pub const SERIAL_ARG: &str = "--serial";
const CONNECT_TIME: Duration = Duration::from_secs(20);

/// Runs a session if the arguments ask for one.
pub fn main(arguments: &[String]) -> Option<ExitCode> {
    let (kind, rest) = arguments.split_first()?;
    let result = match kind.as_str() {
        TELNET_ARG => telnet(rest),
        SERIAL_ARG => serial(rest),
        _ => return None,
    };
    Some(match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(text) => {
            say(&text);
            ExitCode::FAILURE
        }
    })
}

/// The program that a terminal starts for a telnet or serial session: Lotse
/// itself (`own`).
pub fn program(own: String) -> String {
    own
}

/// A line for the user, in a terminal that may not move the cursor back by
/// itself.
fn say(text: &str) {
    let mut out = io::stdout().lock();
    let _ = write!(out, "\r\n{text}\r\n");
    let _ = out.flush();
}

fn stty(arguments: &[&str]) {
    // Without a terminal (a test, a pipe) there is nothing to set.
    let _ = Command::new("stty")
        .args(arguments)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// The terminal that this program runs in, as it was at the start.
struct Own {
    /// What `stty -g` said, to go back to exactly that.
    saved: Option<String>,
}

impl Own {
    fn new() -> Self {
        let out = Command::new("stty")
            .arg("-g")
            .stderr(Stdio::null())
            .output();
        let saved = out
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
            .filter(|text| {
                !text.is_empty() && text.chars().all(|c| c.is_ascii_hexdigit() || c == ':')
            });
        Self { saved }
    }

    /// Keys go on as they are typed (`raw`), or as lines that the terminal
    /// shows and lets the user correct. In lines Ctrl+C and the like are
    /// characters of the line, not signals that would end the session.
    fn set(&self, raw: bool) {
        if raw {
            stty(&["raw", "-echo"]);
            return;
        }
        if let Some(saved) = &self.saved {
            stty(&[saved]);
        }
        stty(&["-isig", "eof", "undef"]);
    }

    fn restore(&self) {
        if let Some(saved) = &self.saved {
            stty(&[saved]);
        }
    }
}

/// Copies what the user types to the other side until either ends.
fn pump_input(mut to: impl Write, change: impl Fn(&[u8]) -> Vec<u8>) {
    let mut input = io::stdin().lock();
    let mut buffer = [0; 4096];
    loop {
        match input.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(count) => {
                let bytes = change(&buffer[..count]);
                if to.write_all(&bytes).and_then(|()| to.flush()).is_err() {
                    break;
                }
            }
        }
    }
}

fn show(bytes: &[u8]) -> bool {
    let mut out = io::stdout().lock();
    out.write_all(bytes).and_then(|()| out.flush()).is_ok()
}

fn telnet(arguments: &[String]) -> Result<(), String> {
    let [host, port] = arguments else {
        return Err("usage: lotse --telnet HOST PORT".to_owned());
    };
    let port: u16 = port.parse().map_err(|_| gettext("The port is invalid."))?;
    let text = gettext("Connecting to {host}, port {port} (telnet, not encrypted)");
    say(&text
        .replace("{host}", host)
        .replace("{port}", &port.to_string()));
    let addresses = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|err| err.to_string())?;
    let mut stream = Err(gettext("The name has no address."));
    for address in addresses {
        match TcpStream::connect_timeout(&address, CONNECT_TIME) {
            Ok(found) => {
                stream = Ok(found);
                break;
            }
            Err(err) => stream = Err(err.to_string()),
        }
    }
    let mut stream = stream?;
    let _ = stream.set_nodelay(true);
    // Lines until the server echoes; set before anything can be typed.
    let own = Own::new();
    own.set(false);
    say(&gettext("Connected."));
    let term = std::env::var("TERM").unwrap_or_default();
    let telnet = Arc::new(Mutex::new(Telnet::new(&term)));
    let mut sender = stream.try_clone().map_err(|err| err.to_string())?;
    let typing = telnet.clone();
    std::thread::spawn(move || {
        let to = stream_writer(&sender);
        pump_input(to, |typed| {
            let telnet = typing.lock().unwrap_or_else(PoisonError::into_inner);
            telnet.send(typed)
        });
        // The user is gone: so is the session.
        let _ = sender.flush();
        std::process::exit(0);
    });
    let mut raw = false;
    let mut buffer = [0; 4096];
    loop {
        let count = match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(count) => count,
        };
        let (parsed, echoes) = {
            let mut telnet = telnet.lock().unwrap_or_else(PoisonError::into_inner);
            let parsed = telnet.receive(&buffer[..count]);
            (parsed, telnet.server_echoes())
        };
        // Before the answer: the server may send its prompt right after it.
        if echoes != raw {
            raw = echoes;
            own.set(raw);
        }
        if !parsed.answer.is_empty() && stream.write_all(&parsed.answer).is_err() {
            break;
        }
        if !show(&parsed.text) {
            break;
        }
    }
    own.restore();
    say(&gettext("The connection was closed."));
    Ok(())
}

fn stream_writer(stream: &TcpStream) -> impl Write + use<> {
    // A clone of a clone: both name the same connection.
    stream.try_clone().ok().map_or_else(
        || Box::new(io::sink()) as Box<dyn Write + Send>,
        |stream| Box::new(stream) as Box<dyn Write + Send>,
    )
}

/// The arguments for stty that set a serial line. `raw` comes first: it
/// clears the input flags, among them those of the flow control.
fn line_settings(serial: &Serial) -> Vec<String> {
    let mut settings = vec![STTY_DEVICE.to_owned(), serial.device.clone()];
    // Bytes as they are, and no waiting for a carrier.
    settings.extend(["raw", "-echo", "clocal", "cread"].map(str::to_owned));
    settings.push(serial.baud.to_string());
    settings.push(format!("cs{}", serial.data_bits));
    let parity = serial.parity != Parity::None;
    let flags: [(&str, bool); 7] = [
        ("parenb", parity),
        ("parodd", serial.parity == Parity::Odd),
        // Check the parity of what arrives, which raw turned off.
        ("inpck", parity),
        ("cstopb", serial.stop_bits == 2),
        ("crtscts", serial.flow == Flow::Hardware),
        ("ixon", serial.flow == Flow::Software),
        ("ixoff", serial.flow == Flow::Software),
    ];
    for (name, on) in flags {
        settings.push(if on {
            name.to_owned()
        } else {
            format!("-{name}")
        });
    }
    settings
}

fn serial(arguments: &[String]) -> Result<(), String> {
    let serial = Plain::serial_from_arguments(arguments).ok_or_else(|| {
        "usage: lotse --serial DEVICE BAUD DATA-BITS PARITY STOP-BITS FLOW".to_owned()
    })?;
    let text = gettext("Opening {device} with {settings}");
    say(&text
        .replace("{device}", &serial.device)
        .replace("{settings}", &serial.describe()));
    // Held open while stty sets the line: closing it last would drop DTR on
    // many adapters, which resets some boards, and pseudo terminals forget
    // their settings. Not blocking, so that it does not wait for a carrier.
    let holder = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
        .open(&serial.device)
        .map_err(|err| format!("{}: {err}", serial.device))?;
    let set = Command::new("stty")
        .args(line_settings(&serial))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
        .map_err(|err| format!("stty: {err}"))?;
    if !set.status.success() {
        let reason = String::from_utf8_lossy(&set.stderr);
        let text = gettext("The line could not be set: {reason}");
        return Err(text.replace("{reason}", reason.trim()));
    }
    // The line no longer waits for a carrier, so this does not hang.
    let mut device = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(&serial.device)
        .map_err(|err| format!("{}: {err}", serial.device))?;
    drop(holder);
    let writer: File = device.try_clone().map_err(|err| err.to_string())?;
    say(&gettext("The line is open."));
    let own = Own::new();
    own.set(true);
    std::thread::spawn(move || {
        pump_input(writer, <[u8]>::to_vec);
        std::process::exit(0);
    });
    let mut buffer = [0; 4096];
    loop {
        match device.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(count) => {
                if !show(&buffer[..count]) {
                    break;
                }
            }
        }
    }
    own.restore();
    say(&gettext("The line was closed."));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stty_gets_every_setting_of_the_line() {
        let mut serial = Serial {
            device: "/dev/ttyUSB0".into(),
            ..Serial::default()
        };
        let plain = "/dev/ttyUSB0 raw -echo clocal cread 9600 cs8 -parenb -parodd -inpck -cstopb -crtscts -ixon -ixoff";
        let expected = |settings: &str| format!("{STTY_DEVICE} {settings}");
        assert_eq!(line_settings(&serial).join(" "), expected(plain));
        serial.baud = 115_200;
        serial.data_bits = 7;
        serial.parity = Parity::Odd;
        serial.stop_bits = 2;
        serial.flow = Flow::Hardware;
        let all = "/dev/ttyUSB0 raw -echo clocal cread 115200 cs7 parenb parodd inpck cstopb crtscts -ixon -ixoff";
        assert_eq!(line_settings(&serial).join(" "), expected(all));
        serial.parity = Parity::Even;
        serial.flow = Flow::Software;
        let settings = line_settings(&serial).join(" ");
        assert!(
            settings.contains(" parenb -parodd inpck ")
                && settings.ends_with(" -crtscts ixon ixoff")
        );
    }

    /// Run with: scripts/ui-test.sh. What stty makes of the settings, read back
    /// from a pseudo terminal of socat; it refuses 7 bits and parity.
    #[test]
    #[ignore = "needs socat"]
    fn a_line_is_set_as_asked() {
        let dir = lotse_core::testdir::TestDir::new("line");
        let (a, b) = (dir.join("a"), dir.join("b"));
        let link = |p: &std::path::Path| format!("pty,link={},raw,echo=0", p.display());
        let mut pair = Command::new("socat")
            .args([link(&a), link(&b)])
            .spawn()
            .expect("socat");
        let start = std::time::Instant::now();
        while !(a.exists() && b.exists()) {
            assert!(start.elapsed().as_secs() < 10, "no pair");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let device = std::fs::canonicalize(&a).expect("device");
        let shown = |serial: &Serial| {
            let set = Command::new("stty")
                .args(line_settings(serial))
                .output()
                .expect("stty");
            assert!(
                set.status.success(),
                "{}",
                String::from_utf8_lossy(&set.stderr)
            );
            let out = Command::new("stty")
                .args(["-a", "-F"])
                .arg(&device)
                .output()
                .expect("stty");
            String::from_utf8_lossy(&out.stdout).replace('\n', " ")
        };
        let mut serial = Serial {
            device: device.display().to_string(),
            baud: 115_200,
            stop_bits: 2,
            flow: Flow::Software,
            ..Serial::default()
        };
        let text = shown(&serial);
        for part in [
            "speed 115200 baud",
            " cs8 ",
            " cstopb ",
            " -crtscts ",
            " ixon ",
            " ixoff ",
            " clocal ",
            " -echo ",
        ] {
            assert!(text.contains(part), "{part} not in {text}");
        }
        serial.flow = Flow::Hardware;
        serial.stop_bits = 1;
        let text = shown(&serial);
        for part in [" -cstopb ", " crtscts ", " -ixon ", " -ixoff "] {
            assert!(text.contains(part), "{part} not in {text}");
        }
        let _ = pair.kill();
        let _ = pair.wait();
    }

    #[test]
    fn wrong_arguments_end_with_a_failure() {
        let words = |list: &[&str]| list.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        for wrong in [
            &["--telnet", "host"][..],
            &["--telnet", "host", "port"],
            &["--telnet", "host", "0x17"],
            &["--serial", "/dev/ttyS0"],
            &["--serial", "ttyS0", "9600", "8", "none", "1", "none"],
            &["--serial", "/dev/ttyS0", "1234", "8", "none", "1", "none"],
            &["--serial", "/dev/ttyS0", "9600", "8", "mark", "1", "none"],
        ] {
            assert_eq!(main(&words(wrong)), Some(ExitCode::FAILURE), "{wrong:?}");
        }
    }

    #[test]
    fn other_arguments_are_not_for_this() {
        assert!(main(&[]).is_none());
        assert!(main(&["--connect".to_owned()]).is_none());
    }
}
