// SPDX-License-Identifier: GPL-3.0-or-later
//! Telnet and serial sessions on Windows: Lotse itself is the program that
//! runs in the terminal of a tab, started as `lotse --telnet HOST PORT` or
//! `lotse --serial ...`, as on Linux. Instead of stty it sets the modes of
//! its console, and a serial port through the device control block.
//!
//! What arrives is written to the console as bytes (WriteFile): the standard
//! output of Rust would refuse bytes that are no UTF-8, which a line may send.
//! What the user types is read through the standard input of Rust, as text.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::mem::ManuallyDrop;
use std::net::{TcpStream, ToSocketAddrs};
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use lotse_core::plain::{Flow, Parity, Plain, Serial};
use lotse_core::telnet::Telnet;
use windows_sys::Win32::Devices::Communication::{
    COMMTIMEOUTS, DCB, GetCommState, SetCommState, SetCommTimeouts,
};
use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, CONSOLE_MODE, DISABLE_NEWLINE_AUTO_RETURN,
    ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_MOUSE_INPUT, ENABLE_PROCESSED_INPUT,
    ENABLE_PROCESSED_OUTPUT, ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    ENABLE_WINDOW_INPUT, GetConsoleCP, GetConsoleMode, GetConsoleOutputCP, GetStdHandle,
    STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetConsoleCP, SetConsoleMode,
    SetConsoleOutputCP, SetStdHandle,
};

use crate::i18n::gettext;

pub const TELNET_ARG: &str = "--telnet";
pub const SERIAL_ARG: &str = "--serial";
const CONNECT_TIME: Duration = Duration::from_secs(20);
/// UTF-8, as a code page of the console.
const UTF8: u32 = 65001;
/// How long a read of a serial port waits for a byte at most: the port
/// handles one call at a time, and what the user types waits meanwhile.
const SERIAL_WAIT_MS: u32 = 50;

/// Runs a session if the arguments ask for one.
pub fn main(arguments: &[String]) -> Option<ExitCode> {
    let (kind, rest) = arguments.split_first()?;
    if kind != TELNET_ARG && kind != SERIAL_ARG {
        return None;
    }
    take_console();
    let result = match kind.as_str() {
        TELNET_ARG => telnet(rest),
        _ => serial(rest),
    };
    Some(match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(text) => {
            say(&text);
            ExitCode::FAILURE
        }
    })
}

/// The program that a terminal starts for a telnet or serial session:
/// `lotse-line.exe` next to this one, if it is there (`own` otherwise).
pub fn program(own: String) -> String {
    let line = std::path::Path::new(&own).with_file_name(LINE_PROGRAM);
    if line.is_file() {
        line.to_string_lossy().into_owned()
    } else {
        own
    }
}

/// The console program next to Lotse (line/src/main.rs).
const LINE_PROGRAM: &str = "lotse-line.exe";

/// Lotse is a program of the Windows subsystem and gets no console by itself,
/// also not the pseudo console of a terminal. `lotse-line` gets it and starts
/// Lotse: Lotse takes over the console of that parent, and the standard
/// handles become those of that console. Without a console of the parent (a
/// test with pipes) the standard handles stay as they are.
fn take_console() {
    // SAFETY: plain calls; the handles opened here stay open for the life of
    // the process, as standard handles.
    unsafe {
        if mode_of(GetStdHandle(STD_OUTPUT_HANDLE)).is_some()
            || AttachConsole(ATTACH_PARENT_PROCESS) == 0
        {
            return;
        }
        for (name, which) in [
            ("CONIN$", STD_INPUT_HANDLE),
            ("CONOUT$", STD_OUTPUT_HANDLE),
            ("CONOUT$", STD_ERROR_HANDLE),
        ] {
            let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
            let handle = CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            );
            if handle != INVALID_HANDLE_VALUE {
                SetStdHandle(which, handle);
            }
        }
    }
}

/// The standard output as a file, which it stays after this.
fn output() -> ManuallyDrop<File> {
    // SAFETY: the handle of the standard output lives as long as the
    // process; ManuallyDrop never closes it.
    ManuallyDrop::new(unsafe { File::from_raw_handle(GetStdHandle(STD_OUTPUT_HANDLE)) })
}

/// Bytes to the terminal; false once it is gone.
fn show(bytes: &[u8]) -> bool {
    let mut out = output();
    out.write_all(bytes).and_then(|()| out.flush()).is_ok()
}

/// A line for the user, in a terminal that may not move the cursor back by
/// itself.
fn say(text: &str) {
    show(format!("\r\n{text}\r\n").as_bytes());
}

fn mode_of(handle: HANDLE) -> Option<CONSOLE_MODE> {
    let mut mode = 0;
    // SAFETY: a standard handle and a place for the mode.
    (unsafe { GetConsoleMode(handle, &mut mode) } != 0).then_some(mode)
}

/// The console that this program runs in, as it was at the start; it is
/// left so again when this goes.
struct Own {
    input: HANDLE,
    output: HANDLE,
    /// The modes at the start; none without a console (a test, a pipe).
    saved: Option<(CONSOLE_MODE, CONSOLE_MODE)>,
    /// The code pages of input and output at the start.
    pages: (u32, u32),
}

/// The input mode for keys as they are typed, as the terminal sends them.
/// Ctrl+C is a character, not an event that would end the session. The
/// lines of the console itself are not used: under a pseudo console its
/// echo lands at other places than the output; `Line` does that instead.
fn input_mode(start: CONSOLE_MODE) -> CONSOLE_MODE {
    let off = ENABLE_PROCESSED_INPUT
        | ENABLE_MOUSE_INPUT
        | ENABLE_WINDOW_INPUT
        | ENABLE_LINE_INPUT
        | ENABLE_ECHO_INPUT;
    (start & !off) | ENABLE_VIRTUAL_TERMINAL_INPUT
}

/// Bytes go to the terminal as they are, escape sequences included.
fn output_mode(start: CONSOLE_MODE) -> CONSOLE_MODE {
    start
        | ENABLE_PROCESSED_OUTPUT
        | ENABLE_VIRTUAL_TERMINAL_PROCESSING
        | DISABLE_NEWLINE_AUTO_RETURN
}

impl Own {
    fn new() -> Self {
        // SAFETY: plain calls for the standard handles.
        let (input, output) = unsafe {
            (
                GetStdHandle(STD_INPUT_HANDLE),
                GetStdHandle(STD_OUTPUT_HANDLE),
            )
        };
        let usable = |h: HANDLE| !h.is_null() && h != INVALID_HANDLE_VALUE;
        let saved = (usable(input) && usable(output))
            .then(|| Some((mode_of(input)?, mode_of(output)?)))
            .flatten();
        // SAFETY: plain calls on the console of this program.
        let pages = unsafe { (GetConsoleCP(), GetConsoleOutputCP()) };
        if let Some((into, out)) = saved {
            // SAFETY: plain calls on the console of this program.
            unsafe {
                SetConsoleCP(UTF8);
                SetConsoleOutputCP(UTF8);
                SetConsoleMode(input, input_mode(into));
                SetConsoleMode(output, output_mode(out));
            }
        }
        Self {
            input,
            output,
            saved,
            pages,
        }
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        if let Some((input, output)) = self.saved {
            // SAFETY: plain calls on the console of this program.
            unsafe {
                SetConsoleMode(self.input, input);
                SetConsoleMode(self.output, output);
                SetConsoleCP(self.pages.0);
                SetConsoleOutputCP(self.pages.1);
            }
        }
    }
}

/// Copies what the user types to the other side until either ends.
fn pump_input(mut to: impl Write, mut change: impl FnMut(&[u8]) -> Vec<u8>) {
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

/// A line that the user types while the server does not echo: shown here,
/// corrected with Backspace, and sent with Enter, as the line discipline of
/// a Unix terminal does. Keys that send escape sequences are left out.
#[derive(Default)]
struct Line {
    text: Vec<u8>,
    /// In an escape sequence: after ESC, or after ESC [ or ESC O.
    escape: Escape,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Escape {
    #[default]
    None,
    Started,
    Sequence,
    /// ESC O and one more byte.
    Single,
}

impl Line {
    /// What to show, and what to send: whole lines, ending with LF.
    fn feed(&mut self, typed: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let (mut shown, mut send) = (Vec::new(), Vec::new());
        for &byte in typed {
            match self.escape {
                Escape::Started => {
                    self.escape = match byte {
                        b'[' => Escape::Sequence,
                        b'O' => Escape::Single,
                        _ => Escape::None,
                    };
                    continue;
                }
                Escape::Sequence => {
                    if (0x40..=0x7e).contains(&byte) {
                        self.escape = Escape::None;
                    }
                    continue;
                }
                Escape::Single => {
                    self.escape = Escape::None;
                    continue;
                }
                Escape::None => {}
            }
            match byte {
                0x1b => self.escape = Escape::Started,
                b'\r' | b'\n' => {
                    shown.extend(b"\r\n");
                    send.append(&mut self.text);
                    send.push(b'\n');
                }
                0x7f | 0x08 => {
                    // One character back, all bytes of it; a control
                    // character was shown in two columns.
                    while self.text.last().is_some_and(|b| (0x80..0xc0).contains(b)) {
                        self.text.pop();
                    }
                    if let Some(gone) = self.text.pop() {
                        let columns = if gone < 0x20 { 2 } else { 1 };
                        for _ in 0..columns {
                            shown.extend(b"\x08 \x08");
                        }
                    }
                }
                0..0x20 => {
                    self.text.push(byte);
                    shown.extend([b'^', byte + 0x40]);
                }
                _ => {
                    self.text.push(byte);
                    shown.push(byte);
                }
            }
        }
        (shown, send)
    }

    /// What was typed of a line so far, which goes as it is once the server
    /// echoes.
    fn take(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.text)
    }
}

fn telnet(arguments: &[String]) -> Result<(), String> {
    let [host, port] = arguments else {
        return Err("usage: lotse --telnet HOST PORT".to_owned());
    };
    let port: u16 = port.parse().map_err(|_| gettext("The port is invalid."))?;
    let own = Own::new();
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
    say(&gettext("Connected."));
    let term = std::env::var("TERM").unwrap_or_default();
    let telnet = Arc::new(Mutex::new(Telnet::new(&term)));
    let sender = stream.try_clone().map_err(|err| err.to_string())?;
    let typing = telnet.clone();
    std::thread::spawn(move || {
        // Lines until the server echoes.
        let mut line = Line::default();
        pump_input(&sender, |typed| {
            let telnet = typing.lock().unwrap_or_else(PoisonError::into_inner);
            if telnet.server_echoes() {
                let mut bytes = line.take();
                bytes.extend_from_slice(typed);
                return telnet.send(&bytes);
            }
            let (shown, send) = line.feed(typed);
            show(&shown);
            telnet.send(&send)
        });
        // The user is gone: so is the session.
        std::process::exit(0);
    });
    let mut buffer = [0; 4096];
    loop {
        let count = match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(count) => count,
        };
        let parsed = {
            let mut telnet = telnet.lock().unwrap_or_else(PoisonError::into_inner);
            telnet.receive(&buffer[..count])
        };
        if !parsed.answer.is_empty() && stream.write_all(&parsed.answer).is_err() {
            break;
        }
        if !show(&parsed.text) {
            break;
        }
    }
    drop(own);
    say(&gettext("The connection was closed."));
    Ok(())
}

/// How a serial line is set: the fields of the device control block that
/// Lotse sets, the rest as the driver has them.
#[derive(Debug, PartialEq, Eq)]
struct Settings {
    baud: u32,
    byte_size: u8,
    parity: u8,
    stop_bits: u8,
    /// fBinary, fParity, the flow control, DTR and RTS on.
    bits: u32,
}

// The bit fields of DCB, from bit 0 on.
const F_BINARY: u32 = 1;
const F_PARITY: u32 = 1 << 1;
const F_OUTX_CTS_FLOW: u32 = 1 << 2;
const F_OUTX_DSR_FLOW: u32 = 1 << 3;
const F_DTR_CONTROL_ENABLE: u32 = 1 << 4;
const F_DTR_CONTROL_MASK: u32 = 3 << 4;
const F_DSR_SENSITIVITY: u32 = 1 << 6;
const F_TX_CONTINUE_ON_XOFF: u32 = 1 << 7;
const F_OUTX: u32 = 1 << 8;
const F_INX: u32 = 1 << 9;
const F_ERROR_CHAR: u32 = 1 << 10;
const F_NULL: u32 = 1 << 11;
const F_RTS_CONTROL_ENABLE: u32 = 1 << 12;
const F_RTS_CONTROL_HANDSHAKE: u32 = 2 << 12;
const F_RTS_CONTROL_MASK: u32 = 3 << 12;
const F_ABORT_ON_ERROR: u32 = 1 << 14;
/// The bits that Lotse sets; the others stay as they were.
const OWN_BITS: u32 = F_BINARY
    | F_PARITY
    | F_OUTX_CTS_FLOW
    | F_OUTX_DSR_FLOW
    | F_DTR_CONTROL_MASK
    | F_DSR_SENSITIVITY
    | F_TX_CONTINUE_ON_XOFF
    | F_OUTX
    | F_INX
    | F_ERROR_CHAR
    | F_NULL
    | F_RTS_CONTROL_MASK
    | F_ABORT_ON_ERROR;

/// Bytes as they are, DTR on, and the flow control that was asked for.
fn settings(serial: &Serial) -> Settings {
    let parity = serial.parity != Parity::None;
    let hardware = serial.flow == Flow::Hardware;
    let software = serial.flow == Flow::Software;
    let mut bits = F_BINARY | F_DTR_CONTROL_ENABLE;
    if parity {
        bits |= F_PARITY;
    }
    if hardware {
        bits |= F_OUTX_CTS_FLOW | F_RTS_CONTROL_HANDSHAKE;
    } else {
        bits |= F_RTS_CONTROL_ENABLE;
    }
    if software {
        bits |= F_OUTX | F_INX;
    }
    Settings {
        baud: serial.baud,
        byte_size: serial.data_bits,
        parity: match serial.parity {
            Parity::None => 0,
            Parity::Odd => 1,
            Parity::Even => 2,
        },
        // ONESTOPBIT is 0, TWOSTOPBITS 2.
        stop_bits: if serial.stop_bits == 2 { 2 } else { 0 },
        bits,
    }
}

/// Sets the line; the reason if the driver refuses.
fn set_line(port: &File, serial: &Serial) -> Result<(), String> {
    let handle = port.as_raw_handle();
    let wanted = settings(serial);
    // SAFETY: a zeroed DCB is valid; the handle is an open port.
    unsafe {
        let mut dcb: DCB = std::mem::zeroed();
        dcb.DCBlength = std::mem::size_of::<DCB>() as u32;
        if GetCommState(handle, &mut dcb) == 0 {
            return Err(io::Error::last_os_error().to_string());
        }
        dcb.BaudRate = wanted.baud;
        dcb.ByteSize = wanted.byte_size;
        dcb.Parity = wanted.parity;
        dcb.StopBits = wanted.stop_bits;
        dcb._bitfield = (dcb._bitfield & !OWN_BITS) | wanted.bits;
        dcb.XonChar = 0x11;
        dcb.XoffChar = 0x13;
        if SetCommState(handle, &dcb) == 0 {
            return Err(io::Error::last_os_error().to_string());
        }
        // A read returns what is there, or waits for one byte a short time.
        let timeouts = COMMTIMEOUTS {
            ReadIntervalTimeout: u32::MAX,
            ReadTotalTimeoutMultiplier: u32::MAX,
            ReadTotalTimeoutConstant: SERIAL_WAIT_MS,
            WriteTotalTimeoutMultiplier: 0,
            WriteTotalTimeoutConstant: 0,
        };
        if SetCommTimeouts(handle, &timeouts) == 0 {
            return Err(io::Error::last_os_error().to_string());
        }
    }
    Ok(())
}

fn serial(arguments: &[String]) -> Result<(), String> {
    let serial = Plain::serial_from_arguments(arguments).ok_or_else(|| {
        "usage: lotse --serial PORT BAUD DATA-BITS PARITY STOP-BITS FLOW".to_owned()
    })?;
    let Some(number) = Serial::port_number(&serial.device) else {
        return Err(gettext("The device must be a port such as COM3."));
    };
    let own = Own::new();
    let text = gettext("Opening {device} with {settings}");
    say(&text
        .replace("{device}", &serial.device)
        .replace("{settings}", &serial.describe()));
    // The name for ports above COM9 as well.
    let path = format!(r"\\.\COM{number}");
    let mut device = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|err| format!("{}: {err}", serial.device))?;
    set_line(&device, &serial).map_err(|reason| {
        gettext("The line could not be set: {reason}").replace("{reason}", &reason)
    })?;
    let writer = device.try_clone().map_err(|err| err.to_string())?;
    say(&gettext("The line is open."));
    std::thread::spawn(move || {
        pump_input(writer, <[u8]>::to_vec);
        std::process::exit(0);
    });
    let mut buffer = [0; 4096];
    loop {
        match device.read(&mut buffer) {
            // Nothing came while the read waited.
            Ok(0) => {}
            Err(_) => break,
            Ok(count) => {
                if !show(&buffer[..count]) {
                    break;
                }
            }
        }
    }
    drop(own);
    say(&gettext("The line was closed."));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_gets_every_setting() {
        let mut serial = Serial {
            device: "COM3".into(),
            ..Serial::default()
        };
        assert_eq!(
            settings(&serial),
            Settings {
                baud: 9600,
                byte_size: 8,
                parity: 0,
                stop_bits: 0,
                bits: F_BINARY | F_DTR_CONTROL_ENABLE | F_RTS_CONTROL_ENABLE,
            }
        );
        serial.baud = 115_200;
        serial.data_bits = 7;
        serial.parity = Parity::Even;
        serial.stop_bits = 2;
        serial.flow = Flow::Hardware;
        let set = settings(&serial);
        assert_eq!(
            (set.baud, set.byte_size, set.parity, set.stop_bits),
            (115_200, 7, 2, 2)
        );
        assert_eq!(
            set.bits,
            F_BINARY | F_PARITY | F_DTR_CONTROL_ENABLE | F_OUTX_CTS_FLOW | F_RTS_CONTROL_HANDSHAKE
        );
        serial.parity = Parity::Odd;
        serial.flow = Flow::Software;
        let set = settings(&serial);
        assert_eq!(set.parity, 1);
        assert_eq!(set.bits & (F_OUTX | F_INX), F_OUTX | F_INX);
        assert_eq!(set.bits & F_OUTX_CTS_FLOW, 0);
        assert_eq!(set.bits & !OWN_BITS, 0);
    }

    #[test]
    fn console_modes() {
        let start = ENABLE_PROCESSED_INPUT | ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | 0x80;
        assert_eq!(input_mode(start), ENABLE_VIRTUAL_TERMINAL_INPUT | 0x80);
        assert_eq!(
            output_mode(0) & ENABLE_VIRTUAL_TERMINAL_PROCESSING,
            ENABLE_VIRTUAL_TERMINAL_PROCESSING
        );
    }

    #[test]
    fn lines_are_typed_here_until_the_server_echoes() {
        let mut line = Line::default();
        assert_eq!(line.feed(b"ls"), (b"ls".to_vec(), Vec::new()));
        // Backspace, an arrow key in two calls, Ctrl+C.
        assert_eq!(line.feed(b"x\x7f"), (b"x\x08 \x08".to_vec(), Vec::new()));
        assert_eq!(line.feed(b"\x1b["), (Vec::new(), Vec::new()));
        assert_eq!(line.feed(b"1;5A\x03"), (b"^C".to_vec(), Vec::new()));
        assert_eq!(
            line.feed(b"\x7f \xc3\xa4\x7f-l\r"),
            (
                b"\x08 \x08\x08 \x08 \xc3\xa4\x08 \x08-l\r\n".to_vec(),
                b"ls -l\n".to_vec()
            )
        );
        assert_eq!(line.feed(b"\x1bOPab"), (b"ab".to_vec(), Vec::new()));
        assert_eq!(line.take(), b"ab");
        assert!(line.take().is_empty());
    }

    #[test]
    fn wrong_arguments_end_with_a_failure() {
        let words = |list: &[&str]| list.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        for wrong in [
            &["--telnet", "host"][..],
            &["--telnet", "host", "port"],
            &["--serial", "COM3"],
            &["--serial", "ttyS0", "9600", "8", "none", "1", "none"],
            &["--serial", "COM3", "1234", "8", "none", "1", "none"],
            &["--serial", "/dev/ttyS0", "9600", "8", "none", "1", "none"],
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
