// SPDX-License-Identifier: GPL-3.0-or-later
//! Copies whole files with several requests in flight, so that the round trip
//! time does not limit the speed.

use std::collections::VecDeque;
use std::future::Future;
use std::sync::Arc;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::task::JoinHandle;

use super::Error;

/// Requests in flight at the same time.
pub const WINDOW: usize = 16;

/// A file that is read by position. `None` at its end; never more than asked for.
pub trait ReadAt: Send + Sync + 'static {
    fn read_at(
        &self,
        offset: u64,
        length: u32,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, Error>> + Send;
}

/// A file that is written by position.
pub trait WriteAt: Send + Sync + 'static {
    fn write_at(
        &self,
        offset: u64,
        data: Vec<u8>,
    ) -> impl Future<Output = Result<(), Error>> + Send;
}

/// Requests in flight, in the order of their positions. Ends them when dropped,
/// which is also how copying is cancelled.
struct Pending<T>(VecDeque<(u64, JoinHandle<Result<T, Error>>)>);

impl<T> Drop for Pending<T> {
    fn drop(&mut self) {
        for (_, request) in &self.0 {
            request.abort();
        }
    }
}

impl<T> Pending<T> {
    async fn next(&mut self) -> Option<(u64, Result<T, Error>)> {
        // It stays in the queue while it is awaited, so that dropping ends it too.
        let (offset, request) = self.0.front_mut()?;
        let (offset, answer) = (*offset, request.await);
        self.0.pop_front();
        // A request that panicked or was ended.
        Some((offset, answer.unwrap_or(Err(Error::Closed))))
    }
}

/// Reads `source` to its end into `out` and returns the number of bytes. `hint`
/// is the size that the server claims; beyond it, requests are sent one by one.
/// `progress` gets the bytes written so far.
pub async fn read_all<S: ReadAt>(
    source: &Arc<S>,
    chunk: u32,
    hint: u64,
    out: &mut (impl AsyncWrite + Unpin),
    progress: &mut (dyn FnMut(u64) + Send),
) -> Result<u64, Error> {
    let step = u64::from(chunk);
    let mut pending = Pending(VecDeque::new());
    let (mut next, mut written) = (0_u64, 0_u64);
    loop {
        while pending.0.len() < WINDOW && (pending.0.is_empty() || next < hint) {
            let (source, offset) = (source.clone(), next);
            let request = tokio::spawn(async move { source.read_at(offset, chunk).await });
            pending.0.push_back((offset, request));
            next = next.checked_add(step).ok_or(Error::Protocol)?;
        }
        let Some((offset, answer)) = pending.next().await else {
            return Ok(written);
        };
        let Some(data) = answer? else {
            return Ok(written);
        };
        let mut got = checked(&data, chunk)?;
        out.write_all(&data).await.map_err(|e| Error::local(&e))?;
        // A server may answer with less than asked for. The rest comes before
        // anything that follows it.
        while got < chunk {
            let rest = chunk - got;
            let Some(data) = source.read_at(offset + u64::from(got), rest).await? else {
                progress(written + u64::from(got));
                return Ok(written + u64::from(got));
            };
            got += checked(&data, rest)?;
            out.write_all(&data).await.map_err(|e| Error::local(&e))?;
        }
        written += step;
        progress(written);
    }
}

/// The length of an answer, which is neither empty nor longer than asked for.
fn checked(data: &[u8], asked: u32) -> Result<u32, Error> {
    match u32::try_from(data.len()) {
        Ok(length) if length > 0 && length <= asked => Ok(length),
        _ => Err(Error::Protocol),
    }
}

/// Writes all of `input` to `target` and returns the number of bytes.
pub async fn write_all<T: WriteAt>(
    target: &Arc<T>,
    chunk: u32,
    input: &mut (impl AsyncRead + Unpin),
    progress: &mut (dyn FnMut(u64) + Send),
) -> Result<u64, Error> {
    let mut pending = Pending(VecDeque::new());
    let (mut offset, mut confirmed) = (0_u64, 0_u64);
    let mut done = false;
    while !done || !pending.0.is_empty() {
        if !done && pending.0.len() < WINDOW {
            let mut data = Vec::new();
            let mut part = (&mut *input).take(u64::from(chunk));
            part.read_to_end(&mut data)
                .await
                .map_err(|e| Error::local(&e))?;
            if data.is_empty() {
                done = true;
                continue;
            }
            let length = data.len() as u64;
            let (target, at) = (target.clone(), offset);
            let request = tokio::spawn(async move { target.write_at(at, data).await });
            pending.0.push_back((length, request));
            offset += length;
            continue;
        }
        if let Some((length, answer)) = pending.next().await {
            answer?;
            confirmed += length;
            progress(confirmed);
        }
    }
    Ok(confirmed)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use super::*;
    use crate::io::tests::block_on;

    /// A file in memory behind a slow line, which counts what is in flight.
    #[derive(Default)]
    struct Fake {
        content: Mutex<Vec<u8>>,
        /// Answers are cut to this length.
        short: Option<usize>,
        delay: Duration,
        flying: AtomicUsize,
        most: AtomicUsize,
        requests: AtomicUsize,
        /// Requests that were answered.
        landed: AtomicUsize,
        /// Sends this instead of data.
        lie: Option<Vec<u8>>,
        fail_at: Option<u64>,
    }

    impl Fake {
        fn with(content: Vec<u8>) -> Self {
            Self {
                content: Mutex::new(content),
                ..Self::default()
            }
        }

        async fn fly(&self) {
            let now = self.flying.fetch_add(1, Ordering::SeqCst) + 1;
            self.most.fetch_max(now, Ordering::SeqCst);
            self.requests.fetch_add(1, Ordering::SeqCst);
            if !self.delay.is_zero() {
                tokio::time::sleep(self.delay).await;
            }
            self.flying.fetch_sub(1, Ordering::SeqCst);
            self.landed.fetch_add(1, Ordering::SeqCst);
        }
    }

    impl ReadAt for Fake {
        async fn read_at(&self, offset: u64, length: u32) -> Result<Option<Vec<u8>>, Error> {
            self.fly().await;
            if self.fail_at.is_some_and(|at| offset >= at) {
                return Err(Error::Denied);
            }
            let content = self.content.lock().expect("lock");
            let start = usize::try_from(offset).expect("offset");
            if start >= content.len() {
                return Ok(None);
            }
            if let Some(lie) = &self.lie {
                return Ok(Some(lie.clone()));
            }
            let wanted = self.short.unwrap_or(usize::MAX).min(length as usize);
            let end = content.len().min(start + wanted);
            Ok(Some(content[start..end].to_vec()))
        }
    }

    impl WriteAt for Fake {
        async fn write_at(&self, offset: u64, data: Vec<u8>) -> Result<(), Error> {
            self.fly().await;
            if self.fail_at.is_some_and(|at| offset >= at) {
                return Err(Error::Denied);
            }
            let mut content = self.content.lock().expect("lock");
            let start = usize::try_from(offset).expect("offset");
            if content.len() < start + data.len() {
                content.resize(start + data.len(), 0);
            }
            content[start..start + data.len()].copy_from_slice(&data);
            Ok(())
        }
    }

    fn pattern(length: usize) -> Vec<u8> {
        (0..length).map(|i| (i * 7 + i / 251) as u8).collect()
    }

    fn read(fake: Fake, chunk: u32, hint: u64) -> (Result<u64, Error>, Vec<u8>, Arc<Fake>, u64) {
        let fake = Arc::new(fake);
        let source = fake.clone();
        let (result, out, last) = block_on(async move {
            let mut out = Vec::new();
            let mut last = 0;
            let result = read_all(&source, chunk, hint, &mut out, &mut |n| last = n).await;
            (result, out, last)
        });
        (result, out, fake, last)
    }

    #[test]
    fn reading_keeps_several_requests_in_flight() {
        let content = pattern(100 * 1000 + 17);
        let mut fake = Fake::with(content.clone());
        fake.delay = Duration::from_millis(30);
        let start = Instant::now();
        let (result, out, fake, last) = read(fake, 1000, content.len() as u64);
        assert_eq!(result, Ok(content.len() as u64));
        assert_eq!(last, content.len() as u64);
        assert!(out == content);
        assert_eq!(fake.most.load(Ordering::SeqCst), WINDOW);
        // One by one it would take three seconds.
        assert!(
            start.elapsed() < Duration::from_millis(1500),
            "{:?}",
            start.elapsed()
        );
    }

    #[test]
    fn short_answers_are_completed_in_order() {
        let content = pattern(10_000);
        for short in [1, 7, 999, 1000, 1001] {
            let mut fake = Fake::with(content.clone());
            fake.short = Some(short);
            let (result, out, _, _) = read(fake, 1000, content.len() as u64);
            assert_eq!(result, Ok(content.len() as u64), "{short}");
            assert!(out == content, "{short}");
        }
    }

    #[test]
    fn the_claimed_size_is_only_a_hint() {
        let content = pattern(5500);
        // Too small, zero, exact, and far too large.
        for hint in [0, 10, 5500, u64::MAX] {
            let (result, out, fake, _) = read(Fake::with(content.clone()), 1000, hint);
            assert_eq!(result, Ok(5500), "{hint}");
            assert!(out == content, "{hint}");
            // An empty hint does not flood the server with requests.
            if hint == 0 {
                assert_eq!(fake.most.load(Ordering::SeqCst), 1);
            }
        }
        let (result, out, fake, _) = read(Fake::with(Vec::new()), 1000, 0);
        assert_eq!((result, out.len()), (Ok(0), 0));
        assert_eq!(fake.requests.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn answers_against_the_protocol_end_the_reading() {
        for lie in [Vec::new(), vec![0; 1001]] {
            let mut fake = Fake::with(pattern(5000));
            fake.lie = Some(lie);
            let (result, out, _, _) = read(fake, 1000, 5000);
            assert_eq!(result, Err(Error::Protocol));
            assert!(out.is_empty());
        }
        let mut fake = Fake::with(pattern(5000));
        fake.fail_at = Some(2000);
        let (result, out, _, _) = read(fake, 1000, 5000);
        assert_eq!(result, Err(Error::Denied));
        assert_eq!(out.len(), 2000);
    }

    #[test]
    fn writing_keeps_several_requests_in_flight() {
        let content = pattern(100 * 1000 + 17);
        let fake = Arc::new(Fake {
            delay: Duration::from_millis(30),
            ..Fake::default()
        });
        let (target, input) = (fake.clone(), content.clone());
        let start = Instant::now();
        let (result, last) = block_on(async move {
            let mut last = 0;
            let result = write_all(&target, 1000, &mut &input[..], &mut |n| last = n).await;
            (result, last)
        });
        assert_eq!(result, Ok(content.len() as u64));
        assert_eq!(last, content.len() as u64);
        assert!(*fake.content.lock().expect("lock") == content);
        assert_eq!(fake.most.load(Ordering::SeqCst), WINDOW);
        assert!(
            start.elapsed() < Duration::from_millis(1500),
            "{:?}",
            start.elapsed()
        );
    }

    #[test]
    fn a_failed_write_ends_the_writing() {
        let fake = Arc::new(Fake {
            fail_at: Some(3000),
            ..Fake::default()
        });
        let target = fake.clone();
        let input = pattern(100_000);
        let result =
            block_on(async move { write_all(&target, 1000, &mut &input[..], &mut |_| ()).await });
        assert_eq!(result, Err(Error::Denied));
        // Not the whole file was sent after the failure.
        assert!(fake.requests.load(Ordering::SeqCst) <= 3 + 2 * WINDOW);
    }

    #[test]
    fn dropping_ends_what_is_in_flight() {
        // Cut while the first requests are surely in flight: with answers
        // after 50 ms and a cut at 120 ms, a busy machine could cut just
        // when all had landed and the next were not sent yet (decision 375).
        let mut fake = Fake::with(pattern(1_000_000));
        fake.delay = Duration::from_millis(400);
        let fake = Arc::new(fake);
        let source = fake.clone();
        block_on(async move {
            let work = async {
                let mut out = Vec::new();
                read_all(&source, 1000, 1_000_000, &mut out, &mut |_| ()).await
            };
            let cut = tokio::time::timeout(Duration::from_millis(100), work).await;
            assert!(cut.is_err());
            let sent = source.requests.load(Ordering::SeqCst);
            let landed = source.landed.load(Ordering::SeqCst);
            assert!(sent > landed, "{sent} sent, {landed} landed");
            // Long enough for what was in flight to land, had it not been
            // given up.
            tokio::time::sleep(Duration::from_millis(600)).await;
            // Nothing new was asked, and what was in flight was given up.
            assert_eq!(source.requests.load(Ordering::SeqCst), sent);
            assert_eq!(source.landed.load(Ordering::SeqCst), landed);
        });
    }
}
