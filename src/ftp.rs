// SPDX-License-Identifier: GPL-3.0-or-later
//! FTP and FTPS (explicit, with AUTH TLS) for the file browser. Everything
//! here runs on the runtime of `crate::io`.
//!
//! Whatever the server sends is untrusted, as with SFTP: replies and listings
//! are limited in size, names are checked in `lotse_core::ftp`, a path is never
//! sent if it could end the command line, and the address in an answer to
//! PASV is not used. A connection that was asked to be encrypted is never
//! continued without TLS.

use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use lotse_core::ftp::{self, Replies, Reply, ReplyError};
use lotse_core::rdp::secret::{Secret, wipe};
use lotse_core::remote::{Attributes, Entry, Kind};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::net::TcpStream;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls;
use tokio_rustls::rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName, UnixTime};

use crate::i18n::gettext;
use crate::sftp::Error;

/// How long the server may take for one answer or one piece of data.
const TIME: Duration = Duration::from_secs(30);
/// Connections to one server at the same time: one for the browser and some
/// for transfers. Servers often allow few per address.
const MAX_CONNECTIONS: usize = 3;

/// Preliminary replies (1xx) read before the final one.
const MAX_PRELIMINARY: usize = 8;

/// Bytes read from a data connection after its end, see `finish`.
const MAX_DRAIN: usize = 1 << 20;

/// What anonymous logins send as their password, as is the custom.
const ANONYMOUS_PASSWORD: &[u8] = b"anonymous@";
/// Entries and bytes of one listing, as with SFTP.
const MAX_ENTRIES: usize = 500_000;
const MAX_LISTING: usize = 64 * 1024 * 1024;

/// What a connection needs. The password stays in memory for the further
/// connections of transfers; it is wiped with the last clone of the client.
pub struct Params {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: Secret,
    /// FTPS: AUTH TLS, and the data protected as well.
    pub secure: bool,
    /// SHA-256 of a certificate that the user accepted, in hex.
    pub trusted: Option<String>,
    /// Whether to use what FEAT offers: MLSD, MLST and MFMT. Off only to
    /// test the plain LIST of servers that do not have them.
    pub features: bool,
}

/// Why the first connection failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectError {
    /// The system does not trust the certificate; the user may.
    Certificate {
        fingerprint: String,
        reason: String,
    },
    /// The server refused the user or the password, with its words.
    Login(String),
    Other(Error),
}

impl From<Error> for ConnectError {
    fn from(error: Error) -> Self {
        Self::Other(error)
    }
}

/// A connection, encrypted or not. Both kinds are Unpin, so the enum is.
enum Conn {
    Plain(TcpStream),
    Tls(Box<tokio_rustls::client::TlsStream<TcpStream>>),
}

impl AsyncRead for Conn {
    fn poll_read(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Plain(stream) => Pin::new(stream).poll_read(context, buffer),
            Self::Tls(stream) => Pin::new(stream.as_mut()).poll_read(context, buffer),
        }
    }
}

impl AsyncWrite for Conn {
    fn poll_write(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        match self.get_mut() {
            Self::Plain(stream) => Pin::new(stream).poll_write(context, bytes),
            Self::Tls(stream) => Pin::new(stream.as_mut()).poll_write(context, bytes),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Plain(stream) => Pin::new(stream).poll_flush(context),
            Self::Tls(stream) => Pin::new(stream.as_mut()).poll_flush(context),
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        match self.get_mut() {
            Self::Plain(stream) => Pin::new(stream).poll_shutdown(context),
            Self::Tls(stream) => Pin::new(stream.as_mut()).poll_shutdown(context),
        }
    }
}

/// The hex SHA-256 of a certificate, as the dialog shows it and the file keeps it.
pub fn fingerprint(der: &[u8]) -> String {
    let provider = rustls::crypto::ring::default_provider();
    let hash = provider.cipher_suites.iter().find_map(|suite| {
        let hash = suite.tls13()?.common.hash_provider;
        (hash.algorithm() == rustls::crypto::hash::HashAlgorithm::SHA256).then_some(hash)
    });
    hash.map(|hash| {
        let mut text = String::with_capacity(64);
        for byte in hash.hash(der).as_ref() {
            text.push_str(&format!("{byte:02x}"));
        }
        text
    })
    .unwrap_or_default()
}

/// Checks like the system, and takes the certificate that the user accepted
/// where the system does not. What it refused is kept for the dialog.
#[derive(Debug)]
struct Verifier {
    system: Arc<dyn ServerCertVerifier>,
    trusted: Option<String>,
    refused: Mutex<Option<(String, String)>>,
    provider: Arc<rustls::crypto::CryptoProvider>,
}

impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        end: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        match self
            .system
            .verify_server_cert(end, intermediates, name, ocsp, now)
        {
            Ok(verified) => Ok(verified),
            Err(error) => {
                let print = fingerprint(end.as_ref());
                if !print.is_empty() && self.trusted.as_deref() == Some(print.as_str()) {
                    return Ok(ServerCertVerified::assertion());
                }
                let mut refused = self.refused.lock().unwrap_or_else(PoisonError::into_inner);
                *refused = Some((print, error.to_string()));
                Err(error)
            }
        }
    }

    // The signatures of the handshake are always checked.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signed: &rustls::DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        rustls::crypto::verify_tls12_signature(message, certificate, signed, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signed: &rustls::DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, certificate, signed, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

struct Tls {
    /// The same for all connections, so that data connections can resume the
    /// session of the control connection, as many servers require.
    connector: TlsConnector,
    name: ServerName<'static>,
    verifier: Arc<Verifier>,
}

impl Tls {
    fn new(host: &str, trusted: Option<String>) -> Result<Self, Error> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let system = rustls_platform_verifier::Verifier::new(provider.clone())
            .map_err(|error| Error::Local(error.to_string()))?;
        let verifier = Arc::new(Verifier {
            system: Arc::new(system),
            trusted,
            refused: Mutex::default(),
            provider: provider.clone(),
        });
        let config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|error| Error::Local(error.to_string()))?
            .dangerous()
            .with_custom_certificate_verifier(verifier.clone())
            .with_no_client_auth();
        let name = ServerName::try_from(host.to_owned()).map_err(|_| Error::Protocol)?;
        Ok(Self {
            connector: TlsConnector::from(Arc::new(config)),
            name,
            verifier,
        })
    }

    /// What an earlier handshake refused does not count for the next one.
    fn forget_refused(&self) {
        let mut refused = self
            .verifier
            .refused
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *refused = None;
    }

    async fn wrap(&self, stream: TcpStream) -> Result<Conn, ConnectError> {
        self.forget_refused();
        let shake = timeout(TIME, self.connector.connect(self.name.clone(), stream)).await;
        match shake {
            Ok(Ok(stream)) => Ok(Conn::Tls(Box::new(stream))),
            Ok(Err(error)) => {
                let refused = self
                    .verifier
                    .refused
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .take();
                match refused {
                    Some((fingerprint, reason)) => Err(ConnectError::Certificate {
                        fingerprint,
                        reason,
                    }),
                    None => Err(Error::Process(error.to_string()).into()),
                }
            }
            Err(_) => Err(Error::Timeout.into()),
        }
    }
}

/// One control connection, logged in.
struct Control {
    conn: Conn,
    replies: Replies,
    peer: SocketAddr,
    /// The server knows MLST and MLSD.
    mlst: bool,
    /// The server can set the time of a file.
    mfmt: bool,
}

/// An answer that is no success, as an error.
fn refused(reply: &Reply) -> Error {
    match reply.code {
        530 | 532 => Error::Denied,
        421 => Error::Closed,
        _ => Error::Server(reply.shown()),
    }
}

fn io_error(error: &std::io::Error) -> Error {
    match error.kind() {
        std::io::ErrorKind::TimedOut => Error::Timeout,
        _ => Error::Closed,
    }
}

async fn connect_tcp(host: &str, port: u16) -> Result<TcpStream, Error> {
    let addresses = timeout(TIME, tokio::net::lookup_host((host, port)))
        .await
        .map_err(|_| Error::Timeout)?
        .map_err(|error| Error::Process(error.to_string()))?;
    let mut last = Error::Process(gettext("The host name has no address."));
    for address in addresses {
        match timeout(TIME, TcpStream::connect(address)).await {
            Ok(Ok(stream)) => {
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
            Ok(Err(error)) => last = Error::Process(error.to_string()),
            Err(_) => last = Error::Timeout,
        }
    }
    Err(last)
}

impl Control {
    async fn open(params: &Params, tls: Option<&Tls>) -> Result<Self, ConnectError> {
        let tcp = connect_tcp(&params.host, params.port).await?;
        let peer = tcp.peer_addr().map_err(|e| Error::Process(e.to_string()))?;
        let mut this = Self {
            conn: Conn::Plain(tcp),
            replies: Replies::default(),
            peer,
            mlst: false,
            mfmt: false,
        };
        let greeting = this.final_reply().await?;
        if !greeting.is_done() {
            return Err(refused(&greeting).into());
        }
        if let Some(tls) = tls {
            let reply = this.ask("AUTH", Some(b"TLS")).await?;
            if reply.code != 234 {
                let text = gettext("The server does not offer encryption (FTPS).");
                return Err(Error::Server(text).into());
            }
            // Nothing that came before the encryption may count after it.
            if this.replies.has_pending() {
                return Err(Error::Protocol.into());
            }
            let Conn::Plain(tcp) = this.conn else {
                return Err(Error::Protocol.into());
            };
            this.conn = tls.wrap(tcp).await?;
        }
        let user = this.ask("USER", Some(params.user.as_bytes())).await?;
        let logged_in = match user.code {
            230 => true,
            331 => {
                let password = match params.password.expose().as_bytes() {
                    b"" if params.user == "anonymous" => ANONYMOUS_PASSWORD,
                    password => password,
                };
                let mut line = ftp::command("PASS", Some(password)).ok_or(Error::Protocol)?;
                let sent = this.send_line(&line).await;
                wipe(&mut line);
                sent?;
                let reply = this.final_reply().await?;
                if reply.code == 230 || reply.code == 202 {
                    true
                } else if reply.code == 530 {
                    return Err(ConnectError::Login(reply.shown()));
                } else {
                    return Err(refused(&reply).into());
                }
            }
            530 => return Err(ConnectError::Login(user.shown())),
            _ => return Err(refused(&user).into()),
        };
        debug_assert!(logged_in);
        if tls.is_some() {
            for (verb, argument) in [("PBSZ", &b"0"[..]), ("PROT", b"P")] {
                let reply = this.ask(verb, Some(argument)).await?;
                if !reply.is_done() {
                    return Err(refused(&reply).into());
                }
            }
        }
        let binary = this.ask("TYPE", Some(b"I")).await?;
        if !binary.is_done() {
            return Err(refused(&binary).into());
        }
        let features = this.ask("FEAT", None).await?;
        let mut facts = None;
        if features.code == 211 && params.features {
            for line in features.text.lines() {
                let feature = line.trim().to_ascii_uppercase();
                this.mlst |= feature.starts_with("MLST");
                this.mfmt |= feature == "MFMT";
                if feature.starts_with("MLST ") {
                    facts = ftp::facts_with_mode(&line.trim()[5..]);
                }
            }
        }
        // The permissions are kept when a file is replaced, so they are
        // asked for where the server has them but does not send them unasked.
        if let (true, Some(facts)) = (this.mlst, facts) {
            let _ = this
                .ask("OPTS", Some(format!("MLST {facts}").as_bytes()))
                .await?;
        }
        Ok(this)
    }

    async fn send_line(&mut self, line: &[u8]) -> Result<(), Error> {
        let write = async {
            self.conn.write_all(line).await?;
            self.conn.flush().await
        };
        match timeout(TIME, write).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => Err(io_error(&error)),
            Err(_) => Err(Error::Timeout),
        }
    }

    /// The next reply. Safe to drop while it waits: what was read stays.
    async fn reply(&mut self) -> Result<Reply, Error> {
        let mut buffer = [0; 4096];
        loop {
            match self.replies.take() {
                Ok(Some(reply)) => return Ok(reply),
                Ok(None) => {}
                Err(ReplyError::TooLong | ReplyError::Invalid) => return Err(Error::Protocol),
            }
            let count = match timeout(TIME, self.conn.read(&mut buffer)).await {
                Ok(Ok(0)) => return Err(Error::Closed),
                Ok(Ok(count)) => count,
                Ok(Err(error)) => return Err(io_error(&error)),
                Err(_) => return Err(Error::Timeout),
            };
            self.replies.push(&buffer[..count]);
        }
    }

    /// The reply after the preliminary ones, of which a few are enough: a
    /// server that sends nothing else does not keep the connection forever.
    async fn final_reply(&mut self) -> Result<Reply, Error> {
        for _ in 0..MAX_PRELIMINARY {
            let reply = self.reply().await?;
            if !reply.is_preliminary() {
                return Ok(reply);
            }
        }
        Err(Error::Protocol)
    }

    async fn ask(&mut self, verb: &str, argument: Option<&[u8]>) -> Result<Reply, Error> {
        let line = ftp::command(verb, argument).ok_or_else(unusable_name)?;
        self.send_line(&line).await?;
        self.final_reply().await
    }

    /// Opens a data connection and sends the command that uses it. Passive
    /// only; the address is that of the control connection.
    async fn data(
        &mut self,
        verb: &str,
        argument: Option<&[u8]>,
        tls: Option<&Tls>,
    ) -> Result<Conn, Error> {
        let line = ftp::command(verb, argument).ok_or_else(unusable_name)?;
        let extended = self.ask("EPSV", None).await?;
        let port = if extended.code == 229 {
            ftp::epsv_port(&extended.text).ok_or(Error::Protocol)?
        } else {
            let passive = self.ask("PASV", None).await?;
            if passive.code != 227 {
                return Err(refused(&passive));
            }
            ftp::pasv_port(&passive.text).ok_or(Error::Protocol)?
        };
        let address = SocketAddr::new(self.peer.ip(), port);
        let tcp = match timeout(TIME, TcpStream::connect(address)).await {
            Ok(Ok(tcp)) => tcp,
            Ok(Err(error)) => return Err(Error::Process(error.to_string())),
            Err(_) => return Err(Error::Timeout),
        };
        self.send_line(&line).await?;
        let Some(tls) = tls else {
            let reply = self.reply().await?;
            if !reply.is_preliminary() {
                return Err(refused(&reply));
            }
            return Ok(Conn::Plain(tcp));
        };
        // Servers differ in whether they answer before or after the
        // handshake; a refusal ends the wait for it.
        tls.forget_refused();
        let shake = timeout(TIME, tls.connector.connect(tls.name.clone(), tcp));
        tokio::pin!(shake);
        let mut answered = false;
        let conn = loop {
            tokio::select! {
                result = &mut shake => match result {
                    Ok(Ok(stream)) => break Conn::Tls(Box::new(stream)),
                    Ok(Err(error)) => return Err(Error::Process(error.to_string())),
                    Err(_) => return Err(Error::Timeout),
                },
                reply = self.reply(), if !answered => {
                    let reply = reply?;
                    if !reply.is_preliminary() {
                        return Err(refused(&reply));
                    }
                    answered = true;
                }
            }
        };
        if !answered {
            let reply = self.reply().await?;
            if !reply.is_preliminary() {
                return Err(refused(&reply));
            }
        }
        Ok(conn)
    }

    /// Ends a data connection and reads the reply about it.
    async fn finish(&mut self, mut conn: Conn) -> Result<(), Error> {
        let _ = timeout(TIME, conn.shutdown()).await;
        // Until the server closes as well: closing with bytes unread, such
        // as the session tickets of TLS 1.3 after an upload, would reset the
        // connection before the server has read everything.
        // At most a little and for a while: a server that keeps sending
        // does not keep the connection forever.
        let drain = async {
            let mut rest = [0; 4096];
            let mut left = MAX_DRAIN;
            while left > 0 {
                match conn.read(&mut rest).await {
                    Ok(count @ 1..) => left = left.saturating_sub(count),
                    _ => break,
                }
            }
        };
        let _ = timeout(TIME, drain).await;
        drop(conn);
        let reply = self.final_reply().await?;
        if reply.is_done() {
            Ok(())
        } else {
            Err(refused(&reply))
        }
    }

    async fn listing(&mut self, path: &[u8], tls: Option<&Tls>) -> Result<Vec<Entry>, Error> {
        // LIST takes options in its argument on many servers: it lists the
        // working folder instead.
        let (verb, argument) = if self.mlst {
            ("MLSD", Some(path))
        } else {
            let moved = self.ask("CWD", Some(path)).await?;
            if !moved.is_done() {
                return Err(missing(&moved));
            }
            ("LIST", None)
        };
        let mut conn = self.data(verb, argument, tls).await?;
        let mut bytes = Vec::new();
        let mut buffer = [0; 16 * 1024];
        loop {
            let count = match timeout(TIME, conn.read(&mut buffer)).await {
                Ok(Ok(count)) => count,
                Ok(Err(error)) => return Err(io_error(&error)),
                Err(_) => return Err(Error::Timeout),
            };
            if count == 0 {
                break;
            }
            if bytes.len() + count > MAX_LISTING {
                return Err(Error::TooMuch);
            }
            bytes.extend_from_slice(&buffer[..count]);
        }
        self.finish(conn).await?;
        let mut entries = Vec::new();
        for line in bytes.split(|b| *b == b'\n') {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            if line.len() > ftp::MAX_LINE {
                return Err(Error::Protocol);
            }
            let entry = if self.mlst {
                ftp::mlsd_entry(line)
            } else {
                ftp::list_entry(line)
            };
            entries.extend(entry);
            if entries.len() > MAX_ENTRIES {
                return Err(Error::TooMuch);
            }
        }
        Ok(entries)
    }

    async fn attributes(&mut self, path: &[u8]) -> Result<Attributes, Error> {
        if self.mlst {
            let reply = self.ask("MLST", Some(path)).await?;
            if reply.code == 550 {
                return Err(Error::NotFound);
            }
            if !reply.is_done() {
                return Err(refused(&reply));
            }
            // The facts are on the line that begins with a space.
            let line = reply.text.lines().find(|l| l.starts_with(' '));
            return line
                .and_then(|line| ftp::mlst_attributes(line.trim_start().as_bytes()))
                .ok_or(Error::Protocol);
        }
        let folder = self.ask("CWD", Some(path)).await?;
        if folder.is_done() {
            return Ok(Attributes {
                kind: Kind::Directory,
                size: None,
                modified: None,
                mode: None,
            });
        }
        let size = self.ask("SIZE", Some(path)).await?;
        match size.code {
            213 => Ok(Attributes {
                kind: Kind::File,
                size: size.text.trim().parse().ok(),
                modified: None,
                mode: None,
            }),
            550 => Err(Error::NotFound),
            _ => Err(refused(&size)),
        }
    }
}

fn unusable_name() -> Error {
    Error::Server(gettext("This name cannot be sent to an FTP server."))
}

fn missing(reply: &Reply) -> Error {
    if reply.code == 550 {
        Error::NotFound
    } else {
        refused(reply)
    }
}

struct Inner {
    params: Params,
    tls: Option<Tls>,
    idle: Mutex<Vec<Control>>,
    slots: Arc<Semaphore>,
    /// The server can set the time of a file, as the first login found.
    mfmt: bool,
}

/// Cheap to clone; the connections end with the last clone.
#[derive(Clone)]
pub struct Client(Arc<Inner>);

/// A connection lent out, which goes back when it is done.
struct Lent<'a> {
    client: &'a Client,
    control: Control,
    _slot: OwnedSemaphorePermit,
}

impl Lent<'_> {
    fn control(&mut self) -> &mut Control {
        &mut self.control
    }

    /// Back for the next one, unless it failed in a way that may have left
    /// it out of step.
    fn done<T>(self, result: Result<T, Error>) -> Result<T, Error> {
        let usable = match &result {
            Ok(_) => true,
            Err(error) => matches!(error, Error::NotFound | Error::Denied | Error::Server(_)),
        };
        if usable {
            self.client.give_back(self.control);
        }
        result
    }
}

impl Client {
    /// Logs in. The first connection says what was wrong, for the dialogs.
    pub async fn connect(params: Params) -> Result<Self, ConnectError> {
        let tls = match params.secure {
            true => Some(Tls::new(&params.host, params.trusted.clone())?),
            false => None,
        };
        let control = Control::open(&params, tls.as_ref()).await?;
        Ok(Self(Arc::new(Inner {
            params,
            tls,
            mfmt: control.mfmt,
            idle: Mutex::new(vec![control]),
            slots: Arc::new(Semaphore::new(MAX_CONNECTIONS)),
        })))
    }

    fn give_back(&self, control: Control) {
        let mut idle = self.0.idle.lock().unwrap_or_else(PoisonError::into_inner);
        idle.push(control);
    }

    fn take_idle(&self) -> Option<Control> {
        let mut idle = self.0.idle.lock().unwrap_or_else(PoisonError::into_inner);
        idle.pop()
    }

    async fn lend(&self) -> Result<Lent<'_>, Error> {
        let slot = self
            .0
            .slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| Error::Closed)?;
        while let Some(mut control) = self.take_idle() {
            // One that the server has dropped meanwhile is not used.
            if control.ask("NOOP", None).await.is_ok_and(|r| r.is_done()) {
                return Ok(self.lent(control, slot));
            }
        }
        let opened = Control::open(&self.0.params, self.0.tls.as_ref()).await;
        let error = match opened {
            Ok(control) => return Ok(self.lent(control, slot)),
            Err(ConnectError::Other(error)) => error,
            Err(ConnectError::Login(_)) => Error::Denied,
            Err(ConnectError::Certificate { .. }) => Error::Protocol,
        };
        // A server that allows fewer connections than this program uses
        // answers 421: then one of the others is waited for.
        let others = MAX_CONNECTIONS - self.0.slots.available_permits() > 1;
        if error != Error::Closed || !others {
            return Err(error);
        }
        let wait = async {
            loop {
                tokio::time::sleep(Duration::from_millis(100)).await;
                if let Some(control) = self.take_idle() {
                    return control;
                }
            }
        };
        match timeout(TIME * 4, wait).await {
            Ok(control) => Ok(self.lent(control, slot)),
            Err(_) => Err(error),
        }
    }

    fn lent(&self, control: Control, slot: OwnedSemaphorePermit) -> Lent<'_> {
        Lent {
            client: self,
            control,
            _slot: slot,
        }
    }

    pub async fn real_path(&self, path: &[u8]) -> Result<Vec<u8>, Error> {
        let mut lent = self.lend().await?;
        let result = async {
            let control = lent.control();
            if path != b"." {
                let moved = control.ask("CWD", Some(path)).await?;
                if !moved.is_done() {
                    return Err(missing(&moved));
                }
            }
            let reply = control.ask("PWD", None).await?;
            if reply.code != 257 {
                return Err(refused(&reply));
            }
            ftp::pwd_path(&reply.raw).ok_or(Error::Protocol)
        }
        .await;
        lent.done(result)
    }

    pub async fn list(&self, path: &[u8]) -> Result<Vec<Entry>, Error> {
        let mut lent = self.lend().await?;
        let tls = self.0.tls.as_ref();
        let result = lent.control().listing(path, tls).await;
        lent.done(result)
    }

    /// FTP does not tell links from what they point to.
    pub async fn stat(&self, path: &[u8]) -> Result<Attributes, Error> {
        self.lstat(path).await
    }

    pub async fn lstat(&self, path: &[u8]) -> Result<Attributes, Error> {
        let mut lent = self.lend().await?;
        let result = lent.control().attributes(path).await;
        lent.done(result)
    }

    pub async fn download(
        &self,
        path: &[u8],
        out: &mut (impl AsyncWrite + Unpin),
        progress: &mut (dyn FnMut(u64) + Send),
    ) -> Result<u64, Error> {
        let mut lent = self.lend().await?;
        let tls = self.0.tls.as_ref();
        let result = async {
            let control = lent.control();
            let mut conn = control.data("RETR", Some(path), tls).await?;
            let mut length = 0;
            let mut buffer = vec![0; 64 * 1024];
            loop {
                let count = match timeout(TIME, conn.read(&mut buffer)).await {
                    Ok(Ok(count)) => count,
                    Ok(Err(error)) => return Err(io_error(&error)),
                    Err(_) => return Err(Error::Timeout),
                };
                if count == 0 {
                    break;
                }
                out.write_all(&buffer[..count])
                    .await
                    .map_err(|e| Error::Local(e.to_string()))?;
                length += count as u64;
                progress(length);
            }
            control.finish(conn).await?;
            Ok(length)
        }
        .await;
        lent.done(result)
    }

    /// With `new_only` an existing file is an error; FTP cannot make sure of
    /// that in one step, so it is asked first.
    pub async fn upload(
        &self,
        path: &[u8],
        input: &mut (impl AsyncRead + Unpin),
        new_only: bool,
        progress: &mut (dyn FnMut(u64) + Send),
    ) -> Result<u64, Error> {
        let mut lent = self.lend().await?;
        let tls = self.0.tls.as_ref();
        let result = async {
            let control = lent.control();
            if new_only {
                match control.attributes(path).await {
                    Err(Error::NotFound) => {}
                    Ok(_) => return Err(Error::Server(gettext("The file exists already."))),
                    Err(error) => return Err(error),
                }
            }
            let mut conn = control.data("STOR", Some(path), tls).await?;
            let mut length = 0;
            let mut buffer = vec![0; 64 * 1024];
            loop {
                let count = input
                    .read(&mut buffer)
                    .await
                    .map_err(|e| Error::Local(e.to_string()))?;
                if count == 0 {
                    break;
                }
                match timeout(TIME, conn.write_all(&buffer[..count])).await {
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => return Err(io_error(&error)),
                    Err(_) => return Err(Error::Timeout),
                }
                length += count as u64;
                progress(length);
            }
            control.finish(conn).await?;
            Ok(length)
        }
        .await;
        lent.done(result)
    }

    pub async fn make_dir(&self, path: &[u8]) -> Result<(), Error> {
        let mut lent = self.lend().await?;
        let result = async {
            let reply = lent.control().ask("MKD", Some(path)).await?;
            if reply.is_done() {
                Ok(())
            } else {
                Err(refused(&reply))
            }
        }
        .await;
        lent.done(result)
    }

    pub async fn remove(&self, path: &[u8]) -> Result<(), Error> {
        let mut lent = self.lend().await?;
        let result = async {
            let reply = lent.control().ask("DELE", Some(path)).await?;
            if reply.is_done() {
                Ok(())
            } else {
                Err(refused(&reply))
            }
        }
        .await;
        lent.done(result)
    }

    /// An empty folder.
    pub async fn remove_dir(&self, path: &[u8]) -> Result<(), Error> {
        let mut lent = self.lend().await?;
        let result = async {
            let reply = lent.control().ask("RMD", Some(path)).await?;
            if reply.is_done() {
                Ok(())
            } else {
                Err(refused(&reply))
            }
        }
        .await;
        lent.done(result)
    }

    /// RNFR and RNTO. Whether an existing `to` is replaced depends on the
    /// server.
    pub async fn rename(&self, from: &[u8], to: &[u8]) -> Result<(), Error> {
        let mut lent = self.lend().await?;
        let result = async {
            let control = lent.control();
            let reply = control.ask("RNFR", Some(from)).await?;
            if reply.code != 350 {
                return Err(refused(&reply));
            }
            let reply = control.ask("RNTO", Some(to)).await?;
            if reply.is_done() {
                Ok(())
            } else {
                Err(refused(&reply))
            }
        }
        .await;
        lent.done(result)
    }

    /// SITE CHMOD, which many servers on Unix know.
    pub async fn set_mode(&self, path: &[u8], mode: u32) -> Result<(), Error> {
        let mut lent = self.lend().await?;
        let result = async {
            let mut argument = format!("CHMOD {:o} ", mode & 0o7777).into_bytes();
            argument.extend_from_slice(path);
            let reply = lent.control().ask("SITE", Some(&argument)).await?;
            if reply.is_done() {
                Ok(())
            } else {
                Err(refused(&reply))
            }
        }
        .await;
        lent.done(result)
    }

    /// Where the server knows MFMT; otherwise the time stays as the server set it.
    pub async fn set_modified(&self, path: &[u8], seconds: u32) -> Result<(), Error> {
        if !self.0.mfmt {
            return Err(Error::Server("MFMT".to_owned()));
        }
        let mut lent = self.lend().await?;
        let result = async {
            let control = lent.control();
            if !control.mfmt {
                return Err(Error::Server("MFMT".to_owned()));
            }
            let mut argument = ftp::mlsd_time_text(seconds).into_bytes();
            argument.push(b' ');
            argument.extend_from_slice(path);
            let reply = control.ask("MFMT", Some(&argument)).await?;
            if reply.is_done() {
                Ok(())
            } else {
                Err(refused(&reply))
            }
        }
        .await;
        lent.done(result)
    }
}

// Their servers, files and signals are those of Unix; on Windows they run
// once the parts they test are there (docs/PORTING.md).
#[cfg(all(test, unix))]
pub mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};

    /// A test server on 127.0.0.1 that ends with the test.
    pub struct Server {
        child: Child,
        pub root: lotse_core::testdir::TestDir,
        /// The certificate of an FTPS server.
        pub cert: Option<PathBuf>,
        pub port: u16,
    }

    impl Drop for Server {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    fn folder(name: &str) -> lotse_core::testdir::TestDir {
        let root = lotse_core::testdir::TestDir::new(&format!("ftp-{name}"));
        std::fs::create_dir_all(root.join("files/sub dir/deep")).expect("dir");
        std::fs::write(root.join("files/one.txt"), "one\n").expect("write");
        root
    }

    /// Until the server of the test listens. It must be its own: a port in
    /// use before, or a server that ended, would test another one.
    fn wait_for(child: &mut Child, port: u16) {
        let start = std::time::Instant::now();
        while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "no server on {port}"
            );
            assert!(
                child.try_wait().ok().flatten().is_none(),
                "the server on {port} ended"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(
            child.try_wait().ok().flatten().is_none(),
            "the server on {port} ended"
        );
    }

    fn port_is_free(port: u16) {
        let used = std::net::TcpStream::connect(("127.0.0.1", port)).is_ok();
        assert!(!used, "port {port} is in use: another test run?");
    }

    /// pyftpdlib with the user "me" and the password "secret".
    pub fn plain_server(name: &str, port: u16) -> Server {
        server_with(name, port, &["-u", "me", "-P", "secret"])
    }

    fn server_with(name: &str, port: u16, login: &[&str]) -> Server {
        port_is_free(port);
        let root = folder(name);
        let mut child = Command::new("python3")
            .args(["-m", "pyftpdlib", "-i", "127.0.0.1", "-w"])
            .args(login)
            .args(["-p", &port.to_string(), "-d"])
            .arg(root.join("files"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("pyftpdlib");
        wait_for(&mut child, port);
        Server {
            child,
            root,
            cert: None,
            port,
        }
    }

    /// tests/ftps_server.py with a certificate made for the test.
    pub fn tls_server(name: &str, port: u16) -> Server {
        port_is_free(port);
        let root = folder(name);
        let (cert, key) = (root.join("cert.pem"), root.join("key.pem"));
        let made = Command::new("openssl")
            .args([
                "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
            ])
            .args(["-subj", "/CN=localhost", "-keyout"])
            .arg(&key)
            .arg("-out")
            .arg(&cert)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("openssl");
        assert!(made.success());
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ftps_server.py");
        let mut child = Command::new("python3")
            .arg(script)
            .arg(port.to_string())
            .arg(root.join("files"))
            .args([&cert, &key])
            .args(["me", "secret"])
            .stdout(Stdio::null())
            .spawn()
            .expect("server");
        wait_for(&mut child, port);
        Server {
            child,
            root,
            cert: Some(cert),
            port,
        }
    }

    /// The fingerprint as openssl says it.
    pub fn openssl_fingerprint(cert: &Path) -> String {
        let out = Command::new("openssl")
            .args(["x509", "-noout", "-fingerprint", "-sha256", "-in"])
            .arg(cert)
            .output()
            .expect("openssl");
        let text = String::from_utf8_lossy(&out.stdout);
        let hex = text.split('=').nth(1).unwrap_or_default();
        hex.chars()
            .filter(char::is_ascii_hexdigit)
            .map(|c| c.to_ascii_lowercase())
            .collect()
    }

    pub fn params(port: u16, password: &str, secure: bool) -> Params {
        Params {
            host: "127.0.0.1".into(),
            port,
            user: "me".into(),
            password: Secret::new(password.into()),
            secure,
            trusted: None,
            features: true,
        }
    }

    fn run<T>(work: impl std::future::Future<Output = T>) -> T {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("runtime")
            .block_on(work)
    }

    fn names(entries: &[Entry]) -> Vec<String> {
        let mut names: Vec<String> = entries
            .iter()
            .map(|e| String::from_utf8_lossy(&e.name).into_owned())
            .collect();
        names.sort();
        names
    }

    /// What both kinds of servers must do alike.
    async fn browse_and_transfer(client: &Client, root: &Path) {
        let home = client.real_path(b".").await.expect("home");
        assert_eq!(home, b"/");
        let entries = client.list(b"/").await.expect("list");
        assert_eq!(names(&entries), ["one.txt", "sub dir"]);
        let one = entries.iter().find(|e| e.name == b"one.txt").expect("one");
        assert_eq!(
            (one.attributes.kind, one.attributes.size),
            (Kind::File, Some(4))
        );
        assert_eq!(
            client.real_path(b"/sub dir").await.as_deref(),
            Ok(&b"/sub dir"[..])
        );
        let dir = client.lstat(b"/sub dir").await.expect("dir");
        assert_eq!(dir.kind, Kind::Directory);
        assert_eq!(client.lstat(b"/none").await, Err(Error::NotFound));
        let mut out = Vec::new();
        let length = client
            .download(b"/one.txt", &mut out, &mut |_| {})
            .await
            .expect("download");
        assert_eq!((length, out.as_slice()), (4, &b"one\n"[..]));
        // Up, not over an existing file when it must be new, and a folder.
        let data = vec![7_u8; 300_000];
        let mut seen = 0;
        let length = client
            .upload(b"/sub dir/up.bin", &mut data.as_slice(), true, &mut |n| {
                seen = n
            })
            .await
            .expect("upload");
        assert_eq!((length, seen), (300_000, 300_000));
        let written = std::fs::read(root.join("files/sub dir/up.bin")).expect("read");
        assert_eq!(written, data);
        let again = client
            .upload(b"/sub dir/up.bin", &mut &b"x"[..], true, &mut |_| {})
            .await;
        assert!(again.is_err());
        client.make_dir(b"/new").await.expect("mkdir");
        assert!(root.join("files/new").is_dir());
        client
            .set_modified(b"/one.txt", 1_000_000_000)
            .await
            .expect("time");
        let entries = client.list(b"/").await.expect("list");
        let one = entries.iter().find(|e| e.name == b"one.txt").expect("one");
        assert_eq!(one.attributes.modified, Some(1_000_000_000));
        // Several at the same time, over several connections.
        let (a, b) = tokio::join!(client.list(b"/sub dir"), client.list(b"/"));
        assert_eq!(names(&a.expect("a")), ["deep", "up.bin"]);
        assert_eq!(names(&b.expect("b")), ["new", "one.txt", "sub dir"]);
        // A name that would end the command line is never sent.
        let hostile = client.list(b"/x\r\nDELE /one.txt").await;
        assert!(matches!(hostile, Err(Error::Server(_))), "{hostile:?}");
        assert!(root.join("files/one.txt").exists());
    }

    /// A file that exists is replaced through a temporary file and RNFR/RNTO
    /// and keeps its permissions; a cancelled replace leaves it whole.
    async fn replace_through_a_temporary_file(client: &Client, root: &std::path::Path) {
        use crate::transfers::{self, Answer, Event, Request};
        use std::os::unix::fs::PermissionsExt;
        let target = root.join("files/one.txt");
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640)).expect("mode");
        let local = root.join("local");
        std::fs::create_dir_all(&local).expect("mkdir");
        std::fs::write(local.join("one.txt"), b"replaced\n").expect("write");
        let start = |file: &str| {
            let (events, mut inbox) = tokio::sync::mpsc::unbounded_channel();
            let request = Request::Upload {
                files: vec![local.join(file)],
                into: b"/".to_vec(),
            };
            let work = tokio::spawn(transfers::run(
                crate::sftp::Client::Ftp(client.clone()),
                request,
                events,
            ));
            let watch = tokio::spawn(async move {
                let mut left = Vec::new();
                while let Some(event) = inbox.recv().await {
                    match event {
                        Event::Ask { reply, .. } => drop(reply.send(Answer::Overwrite)),
                        Event::AskDirect { .. } => panic!("a temporary file can be made"),
                        Event::LeftBehind { name } => left.push(name),
                        Event::Progress { .. } => {}
                    }
                }
                left
            });
            (work, watch)
        };
        let (work, _) = start("one.txt");
        let summary = work.await.expect("run");
        assert_eq!((summary.files, summary.failed), (1, 0), "{summary:?}");
        // FTP does not tell the owner; the permissions are kept.
        assert_eq!(summary.notes.len(), 1, "{:?}", summary.notes);
        assert!(
            summary.notes[0].contains("owner of “one.txt”"),
            "{:?}",
            summary.notes
        );
        assert_eq!(std::fs::read(&target).expect("read"), b"replaced\n");
        let mode = std::fs::metadata(&target)
            .expect("stat")
            .permissions()
            .mode();
        assert_eq!(mode & 0o7777, 0o640);
        let parts = |dir: &std::path::Path| -> Vec<String> {
            std::fs::read_dir(dir)
                .expect("read")
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|name| name.contains(".lotse-"))
                .collect()
        };
        assert_eq!(parts(&root.join("files")), Vec::<String>::new());
        // Cancelled while the new content goes over.
        let old: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(root.join("files/big.bin"), &old).expect("write");
        std::fs::write(local.join("big.bin"), vec![9u8; 64 * 1024 * 1024]).expect("write");
        let (work, watch) = start("big.bin");
        let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while std::time::Instant::now() < end && !work.is_finished() {
            let started = std::fs::read_dir(root.join("files"))
                .expect("read")
                .flatten()
                .any(|e| {
                    let length = e.metadata().map(|m| m.len()).unwrap_or(0);
                    if e.file_name() == "big.bin" {
                        length != 300_000
                    } else {
                        e.file_name().to_string_lossy().contains(".lotse-") && length > 0
                    }
                });
            if started {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
        work.abort();
        assert!(
            work.await.is_err(),
            "the transfer ended before it could be cancelled"
        );
        let left = tokio::time::timeout(std::time::Duration::from_secs(10), watch)
            .await
            .expect("the removal ends")
            .expect("watch");
        assert_eq!(left, Vec::<String>::new());
        let now = std::fs::read(root.join("files/big.bin")).expect("read");
        assert!(now == old, "the old file was changed: {} bytes", now.len());
        assert_eq!(parts(&root.join("files")), Vec::<String>::new());
        std::fs::remove_file(root.join("files/big.bin")).expect("remove");
    }

    /// Without MLST the permissions of the old file come from the listing
    /// of its folder: kept, not left at those of the hidden file.
    async fn replace_without_mlst(client: &Client, root: &std::path::Path) {
        use crate::transfers::{self, Answer, Event, Request};
        use std::os::unix::fs::PermissionsExt;
        let target = root.join("files/one.txt");
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640)).expect("mode");
        let local = root.join("local");
        std::fs::write(local.join("one.txt"), b"again\n").expect("write");
        let (events, mut inbox) = tokio::sync::mpsc::unbounded_channel();
        let request = Request::Upload {
            files: vec![local.join("one.txt")],
            into: b"/".to_vec(),
        };
        let work = tokio::spawn(transfers::run(
            crate::sftp::Client::Ftp(client.clone()),
            request,
            events,
        ));
        while let Some(event) = inbox.recv().await {
            match event {
                Event::Ask { reply, .. } => drop(reply.send(Answer::Overwrite)),
                Event::Progress { .. } => {}
                Event::AskDirect { name, .. } | Event::LeftBehind { name } => panic!("{name}"),
            }
        }
        let summary = work.await.expect("run");
        assert_eq!((summary.files, summary.failed), (1, 0), "{summary:?}");
        assert_eq!(summary.notes.len(), 1, "{:?}", summary.notes);
        assert_eq!(std::fs::read(&target).expect("read"), b"again\n");
        let mode = std::fs::metadata(&target)
            .expect("stat")
            .permissions()
            .mode();
        assert_eq!(mode & 0o7777, 0o640);
    }

    /// Run with: scripts/ui-test.sh. FTP against pyftpdlib on 127.0.0.1.
    #[test]
    #[ignore = "needs pyftpdlib"]
    fn ftp_against_pyftpdlib() {
        let server = plain_server("plain", 3404);
        run(async {
            let refused = Client::connect(params(server.port, "wrong", false)).await;
            assert!(matches!(refused, Err(ConnectError::Login(_))));
            let client = Client::connect(params(server.port, "secret", false))
                .await
                .expect("client");
            browse_and_transfer(&client, &server.root).await;
            replace_through_a_temporary_file(&client, &server.root).await;
            // A hostile name on the server: one plain name or nothing.
            std::fs::write(server.root.join("files/a\nb"), "x").expect("write");
            let entries = client.list(b"/").await.expect("list");
            assert!(entries.iter().all(|e| !e.name.contains(&b'\n')));
            // The plain LIST of servers without MLSD.
            let plain = Params {
                features: false,
                ..params(server.port, "secret", false)
            };
            let client = Client::connect(plain).await.expect("client");
            replace_without_mlst(&client, &server.root).await;
            let entries = client.list(b"/sub dir").await.expect("list");
            assert_eq!(names(&entries), ["deep", "up.bin"]);
            let deep = entries.iter().find(|e| e.name == b"deep").expect("deep");
            assert_eq!(deep.attributes.kind, Kind::Directory);
            assert_eq!(
                client.lstat(b"/one.txt").await.map(|a| a.kind),
                Ok(Kind::File)
            );
            assert_eq!(client.lstat(b"/none").await, Err(Error::NotFound));
            // A server without TLS never gets the password when TLS was asked for.
            let secure = Client::connect(params(server.port, "secret", true)).await;
            assert!(
                matches!(&secure, Err(ConnectError::Other(Error::Server(text))) if text.contains("encryption")),
                "{:?}",
                secure.err()
            );
        });
    }

    /// Run with: scripts/ui-test.sh. An anonymous login, as pyftpdlib has it
    /// without a user.
    #[test]
    #[ignore = "needs pyftpdlib"]
    fn ftp_anonymous_against_pyftpdlib() {
        let server = server_with("anon", 3408, &[]);
        run(async {
            let anonymous = Params {
                user: "anonymous".into(),
                ..params(server.port, "", false)
            };
            let client = Client::connect(anonymous).await.expect("client");
            let entries = client.list(b"/").await.expect("list");
            assert_eq!(names(&entries), ["one.txt", "sub dir"]);
        });
    }

    /// Run with: scripts/ui-test.sh. FTPS with a certificate that the system
    /// does not know, accepted by its fingerprint.
    #[test]
    #[ignore = "needs python3 and openssl"]
    fn ftps_with_an_accepted_certificate() {
        let server = tls_server("tls", 3405);
        let expected = openssl_fingerprint(server.cert.as_deref().expect("cert"));
        assert_eq!(expected.len(), 64);
        run(async {
            let unknown = Client::connect(params(server.port, "secret", true)).await;
            let Err(ConnectError::Certificate {
                fingerprint,
                reason,
            }) = unknown
            else {
                panic!("not refused: {:?}", unknown.err());
            };
            assert_eq!(fingerprint, expected);
            assert!(!reason.is_empty());
            let other = Params {
                trusted: Some("ab".repeat(32)),
                ..params(server.port, "secret", true)
            };
            let other = Client::connect(other).await;
            assert!(matches!(other, Err(ConnectError::Certificate { .. })));
            let accepted = Params {
                trusted: Some(expected.clone()),
                ..params(server.port, "secret", true)
            };
            let client = Client::connect(accepted).await.expect("client");
            browse_and_transfer(&client, &server.root).await;
            let wrong = Params {
                trusted: Some(expected),
                ..params(server.port, "wrong", true)
            };
            assert!(matches!(
                Client::connect(wrong).await,
                Err(ConnectError::Login(_))
            ));
        });
    }
}
