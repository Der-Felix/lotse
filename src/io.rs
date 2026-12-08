// SPDX-License-Identifier: GPL-3.0-or-later
//! The runtime for everything that waits for files, processes and servers, on
//! threads of its own. The main thread only awaits results.

use std::future::Future;
use std::process::Stdio;
use std::sync::OnceLock;
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};

fn runtime() -> Option<&'static Runtime> {
    static RUNTIME: OnceLock<Option<Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            Builder::new_multi_thread()
                .worker_threads(2)
                .thread_name("lotse-io")
                .enable_all()
                .build()
                .ok()
        })
        .as_ref()
}

/// Keeps a helper apart from the terminal that Lotse may run in: on Unix in a
/// process group of its own, so that the signals of the terminal (Ctrl+C) are
/// meant for Lotse only; on Windows without a console window of its own.
pub fn apart(command: &mut tokio::process::Command) -> &mut tokio::process::Command {
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(windows)]
    command.creation_flags(crate::platform::CREATE_NO_WINDOW);
    command
}

/// Makes the runtime the one of this thread while the guard lives, for
/// what must be made on it outside of its work (a named pipe).
#[cfg(windows)]
pub fn enter() -> Option<tokio::runtime::EnterGuard<'static>> {
    runtime().map(Runtime::enter)
}

/// Starts work that nobody waits for.
pub fn spawn(work: impl Future<Output = ()> + Send + 'static) {
    if let Some(runtime) = runtime() {
        runtime.spawn(work);
    }
}

/// Runs work on the runtime; to be awaited from any thread, also the main thread.
/// `None` if the work panicked or could not run.
pub async fn run<T: Send + 'static>(work: impl Future<Output = T> + Send + 'static) -> Option<T> {
    runtime()?.spawn(work).await.ok()
}

/// Like `run`, with a handle that can end the work from outside.
pub fn start<T: Send + 'static>(
    work: impl Future<Output = T> + Send + 'static,
) -> Option<tokio::task::JoinHandle<T>> {
    Some(runtime()?.spawn(work))
}

/// Whether a command succeeds within a time. It gets no input, and its output is
/// dropped. Runs on the runtime.
pub async fn succeeds(argv: Vec<String>, time: Duration) -> bool {
    let Some((program, args)) = argv.split_first() else {
        return false;
    };
    let mut command = tokio::process::Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    apart(&mut command);
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    match tokio::time::timeout(time, child.wait()).await {
        Ok(status) => status.is_ok_and(|status| status.success()),
        Err(_) => {
            // Never dropped while it runs: tokio would install a signal handler.
            let _ = child.start_kill();
            let _ = child.wait().await;
            false
        }
    }
}

/// What a command writes, at most `limit` bytes, and its exit code (`None`
/// after a signal), if it ends within a time. It gets no input; what it
/// writes to standard error is dropped. Runs on the runtime.
pub async fn output(
    argv: Vec<String>,
    time: Duration,
    limit: usize,
) -> Option<(Option<i32>, Vec<u8>)> {
    use tokio::io::AsyncReadExt;
    let (program, args) = argv.split_first()?;
    let mut command = tokio::process::Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    apart(&mut command);
    let mut child = command.spawn().ok()?;
    let out = child.stdout.take();
    let work = async {
        let mut said = Vec::new();
        if let Some(out) = out {
            let mut out = out.take(limit as u64);
            let _ = out.read_to_end(&mut said).await;
        }
        (child.wait().await, said)
    };
    match tokio::time::timeout(time, work).await {
        Ok((Ok(status), said)) => Some((status.code(), said)),
        Ok((Err(_), _)) => None,
        Err(_) => {
            let _ = child.start_kill();
            let _ = child.wait().await;
            None
        }
    }
}

/// Why a command did not succeed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// It could not be started.
    Start,
    /// It did not end in time.
    Time,
    /// What it said when it failed, made safe for showing; may be empty.
    Said(String),
}

/// Like `succeeds`, and tells what the command wrote when it failed.
pub async fn answer(argv: Vec<String>, time: Duration) -> Result<(), Failure> {
    use tokio::io::AsyncReadExt;
    let (program, args) = argv.split_first().ok_or(Failure::Start)?;
    let mut command = tokio::process::Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    apart(&mut command);
    let mut child = command.spawn().map_err(|_| Failure::Start)?;
    let errors = child.stderr.take();
    let work = async {
        let mut said = Vec::new();
        if let Some(errors) = errors {
            // The start is enough; the rest is not waited for.
            let _ = errors.take(2048).read_to_end(&mut said).await;
        }
        (child.wait().await, said)
    };
    match tokio::time::timeout(time, work).await {
        Ok((Ok(status), _)) if status.success() => Ok(()),
        Ok((_, said)) => {
            // The line end is no part of what was said.
            Err(Failure::Said(lotse_core::remote::display(
                said.trim_ascii(),
            )))
        }
        Err(_) => {
            let _ = child.start_kill();
            let _ = child.wait().await;
            Err(Failure::Time)
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Runs a future to its end, for tests without a main loop.
    pub fn block_on<T>(work: impl Future<Output = T>) -> T {
        runtime().expect("runtime").block_on(work)
    }

    /// Run with: scripts/ui-test.sh. Not next to the other unit tests: a process
    /// that is being started holds copies of their descriptors for a moment, and a
    /// test of the RDP channel then misses the end of its stream.
    #[test]
    #[ignore = "starts processes"]
    fn commands_succeed_fail_or_run_out_of_time() {
        let argv = |text: &str| text.split(' ').map(str::to_owned).collect::<Vec<_>>();
        let time = Duration::from_secs(10);
        block_on(async move {
            assert!(run(succeeds(argv("true"), time)).await.expect("run"));
            assert!(!run(succeeds(argv("false"), time)).await.expect("run"));
            assert!(!succeeds(argv("lotse-no-such-program"), time).await);
            assert!(!succeeds(Vec::new(), time).await);
            let start = std::time::Instant::now();
            assert!(!succeeds(argv("sleep 30"), Duration::from_millis(100)).await);
            assert!(start.elapsed() < Duration::from_secs(5));
        });
    }

    /// See above for why this is not a plain test.
    #[test]
    #[ignore = "starts processes"]
    fn a_failing_command_tells_what_it_said() {
        let shell = |script: &str| ["sh", "-c", script].map(str::to_owned).to_vec();
        let time = Duration::from_secs(10);
        block_on(async move {
            assert_eq!(answer(shell("echo quiet; exit 0"), time).await, Ok(()));
            let said = answer(shell("printf 'no \\033[2J room\\n' >&2; exit 3"), time).await;
            assert_eq!(said, Err(Failure::Said("no \u{fffd}[2J room".into())));
            assert_eq!(
                answer(shell("exit 1"), time).await,
                Err(Failure::Said(String::new()))
            );
            // Much output does not hold it up, and only its start is kept.
            let much = answer(shell("yes | head -c 300000 >&2; exit 1"), time).await;
            let count = match &much {
                Err(Failure::Said(text)) => text.chars().count(),
                _ => 0,
            };
            assert!(
                (1..=1025).contains(&count),
                "{count} {:?}",
                much.as_ref().map_err(|_| ())
            );
            assert_eq!(
                answer(vec!["lotse-no-such-program".into()], time).await,
                Err(Failure::Start)
            );
            assert_eq!(answer(Vec::new(), time).await, Err(Failure::Start));
            let start = std::time::Instant::now();
            let late = answer(shell("sleep 30"), Duration::from_millis(100)).await;
            assert_eq!(late, Err(Failure::Time));
            assert!(start.elapsed() < Duration::from_secs(5));
        });
    }

    #[test]
    fn work_that_panics_is_reported() {
        let result = block_on(run(async {
            if std::env::var_os("LOTSE_NEVER_SET").is_none() {
                panic!("on purpose");
            }
        }));
        assert_eq!(result, None);
    }
}
