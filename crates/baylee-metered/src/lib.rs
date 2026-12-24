//! A connection that is read at a set pace, measured in bytes.
//!
//! It goes beneath whatever reads frames out of a stream, so that everything
//! that arrives counts, of whatever kind it is. Whoever sends more is not hung
//! up on: they are read later, and the network makes them wait.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::any::Any;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, ready};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::{Instant, Sleep, sleep_until};

#[cfg(feature = "axum")]
mod served;
#[cfg(feature = "axum")]
pub use served::{Accepting, keep_pace};

/// What a read counts for at least, in bytes. Reading a few of them is as much
/// work as reading many, so whoever sends each by itself is slowed by that.
/// A message that comes in one read and is no shorter costs nothing more.
pub const LEAST_A_READ: u32 = 256;

/// How many reads below [`LEAST_A_READ`] in a row a connection is given while
/// more than half of what may come at once is used up. The next one is an
/// error and ends it: whoever is within the pace is long back below the half.
pub const SHORT_READS: u32 = 4096;

/// How fast somebody may send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    kib_a_second: u32,
    kib_at_once: u32,
}

impl Pace {
    /// Kibibytes a second, and how many of them may come at once.
    ///
    /// # Panics
    /// For no byte a second, or more than a gibibyte; in a constant that is an
    /// error of the build.
    #[must_use]
    pub const fn new(kib_a_second: u32, kib_at_once: u32) -> Self {
        assert!(kib_a_second > 0 && kib_a_second <= 1 << 20 && kib_at_once <= 1 << 20);
        Self {
            kib_a_second,
            kib_at_once,
        }
    }

    /// What one byte takes, to the nanosecond.
    fn byte(self) -> Duration {
        Duration::from_secs(1) / (self.kib_a_second * 1024)
    }

    /// How far ahead of the pace somebody may be.
    fn ahead(self) -> Duration {
        self.byte().saturating_mul(self.kib_at_once * 1024)
    }
}

/// Begins and ends the measuring of a connection, for whoever learns only
/// later what is spoken on it and by whom.
#[derive(Clone, Debug, Default)]
pub struct Switch(Arc<Connection>);

#[derive(Debug, Default)]
struct Connection {
    /// The two numbers of its [`Pace`], or nought while nothing is measured.
    pace: AtomicU64,
    kept: Mutex<Vec<Box<dyn Any + Send>>>,
}

impl Switch {
    /// Measures at `pace` from the next read on.
    pub fn on(&self, pace: Pace) {
        let both = u64::from(pace.kib_a_second) << 32 | u64::from(pace.kib_at_once);
        self.0.pace.store(both, Ordering::Release);
    }

    /// Reads as it comes from the next read on.
    pub fn off(&self) {
        self.0.pace.store(0, Ordering::Release);
    }

    /// Keeps `what` for as long as the connection lasts, or a clone of its
    /// switch if that is longer.
    pub fn keep(&self, what: impl Any + Send) {
        let mut kept = self.0.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.push(Box::new(what));
    }

    fn pace(&self) -> Option<Pace> {
        let both = self.0.pace.load(Ordering::Acquire);
        (both != 0).then_some(Pace {
            kib_a_second: (both >> 32) as u32,
            kib_at_once: (both & u64::from(u32::MAX)) as u32,
        })
    }
}

/// A stream that is written as it is and read at the [`Pace`] of its
/// [`Switch`].
#[derive(Debug)]
pub struct Metered<S> {
    stream: S,
    switch: Switch,
    /// When everything measured so far would have been sent at its pace.
    paid: Instant,
    /// Nothing is read before this.
    pause: Pin<Box<Sleep>>,
    /// The reads counted towards [`SHORT_READS`].
    short: u32,
}

impl<S> Metered<S> {
    /// Measures from now on. Needs a runtime with a clock.
    pub fn new(stream: S, pace: Pace) -> Self {
        let metered = Self::later(stream);
        metered.switch.on(pace);
        metered
    }

    /// Read as it comes until its [`Switch`] is on. Needs a runtime with a
    /// clock.
    pub fn later(stream: S) -> Self {
        let now = Instant::now();
        Self {
            stream,
            switch: Switch::default(),
            paid: now,
            pause: Box::pin(sleep_until(now)),
            short: 0,
        }
    }

    /// What begins and ends the measuring.
    #[must_use]
    pub fn switch(&self) -> Switch {
        self.switch.clone()
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Metered<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        into: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = &mut *self;
        let Some(pace) = this.switch.pace() else {
            return Pin::new(&mut this.stream).poll_read(context, into);
        };
        if this.short > SHORT_READS {
            return Poll::Ready(Err(io::Error::other("too many short reads in a row")));
        }
        ready!(this.pause.as_mut().poll(context));
        let before = into.filled().len();
        ready!(Pin::new(&mut this.stream).poll_read(context, into))?;
        let read = u32::try_from(into.filled().len() - before).unwrap_or(u32::MAX);
        let now = Instant::now();
        // By what is used up and not by whether this read had to wait: a timer
        // wakes late, and what comes right after it does not wait.
        if this.paid.saturating_duration_since(now) <= pace.ahead() / 2 {
            this.short = 0;
        } else if read < LEAST_A_READ {
            this.short += 1;
        }
        let read = read.max(LEAST_A_READ);
        this.paid = this.paid.max(now) + pace.byte().saturating_mul(read);
        if this.paid > now + pace.ahead() {
            this.pause.as_mut().reset(this.paid - pace.ahead());
        }
        Poll::Ready(Ok(()))
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Metered<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(context, bytes)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        parts: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write_vectored(context, parts)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, duplex};

    #[tokio::test(start_paused = true)]
    async fn what_may_come_at_once_does_and_the_rest_at_the_pace() {
        // However long somebody was quiet before.
        for quiet in [0, 3600] {
            let (mut sender, stream) = duplex(64 * 1024);
            tokio::spawn(async move { while sender.write_all(&[0; 4096]).await.is_ok() {} });
            let mut stream = Metered::new(stream, Pace::new(256, 2048));
            tokio::time::sleep(Duration::from_secs(quiet)).await;
            let started = Instant::now();
            let mut at_once = vec![0; 2048 * 1024];
            stream.read_exact(&mut at_once).await.unwrap();
            assert!(started.elapsed() < Duration::from_millis(100));
            let mut more = vec![0; 10 * 256 * 1024];
            stream.read_exact(&mut more).await.unwrap();
            let took = started.elapsed().as_secs_f64();
            assert!((9.5..10.5).contains(&took), "{took}");
        }
    }

    /// What reading `kib` takes, in seconds.
    async fn time(stream: &mut Metered<tokio::io::DuplexStream>, kib: usize) -> f64 {
        let started = Instant::now();
        stream.read_exact(&mut vec![0; kib * 1024]).await.unwrap();
        started.elapsed().as_secs_f64()
    }

    #[tokio::test(start_paused = true)]
    async fn only_what_comes_while_the_switch_is_on_is_measured() {
        let (mut sender, stream) = duplex(64 * 1024);
        tokio::spawn(async move { while sender.write_all(&[0; 4096]).await.is_ok() {} });
        let mut stream = Metered::later(stream);
        assert!(time(&mut stream, 10_240).await < 0.1);
        stream.switch().on(Pace::new(256, 2048));
        let took = time(&mut stream, 2048 + 4 * 256).await;
        assert!((3.5..4.5).contains(&took), "{took}");
        // Another pace, from where the last one left it.
        stream.switch().on(Pace::new(64, 0));
        let took = time(&mut stream, 4 * 64).await;
        assert!(took > 3.5, "{took}");
        // Not even what was still to be waited for.
        stream.switch().off();
        assert!(time(&mut stream, 10_240).await < 0.1);
    }

    #[tokio::test(start_paused = true)]
    async fn bytes_that_come_one_by_one_are_no_cheaper_to_send() {
        let (mut sender, stream) = duplex(1);
        tokio::spawn(async move { while sender.write_all(&[0]).await.is_ok() {} });
        let mut stream = Metered::new(stream, Pace::new(1, 1));
        let at_once = 1024 / LEAST_A_READ as usize;
        let started = Instant::now();
        stream.read_exact(&mut vec![0; 9 * at_once]).await.unwrap();
        let took = started.elapsed().as_secs_f64();
        assert!((7.5..8.5).contains(&took), "{took}");
    }

    /// The pace of a seat at the gateway.
    const SEAT: Pace = Pace::new(512, 4096);

    /// Reads `messages` of `bytes` each, one every `apart`, and whether the
    /// connection was still read at the end of them.
    async fn lasts(messages: u32, bytes: usize, apart: Duration) -> bool {
        let (mut sender, stream) = duplex(bytes);
        tokio::spawn(async move {
            let mut next = Instant::now();
            for _ in 0..messages {
                if sender.write_all(&vec![0; bytes]).await.is_err() {
                    return;
                }
                next += apart;
                sleep_until(next).await;
            }
        });
        let mut stream = Metered::new(stream, SEAT);
        let mut into = vec![0; 8 << 10];
        loop {
            match stream.read(&mut into).await {
                Ok(0) => return true,
                Ok(_) => {}
                Err(_) => return false,
            }
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_connection_that_goes_on_with_short_reads_above_the_pace_ends() {
        // At once 16,384 of them, half of that until they count.
        assert!(lasts(8192 + SHORT_READS, 6, Duration::ZERO).await);
        assert!(!lasts(100_000, 6, Duration::ZERO).await);
        // Longer ones only wait.
        assert!(lasts(100_000, LEAST_A_READ as usize, Duration::ZERO).await);
    }

    #[tokio::test(start_paused = true)]
    async fn a_seat_within_its_limits_never_gets_there() {
        // 240 messages a second for ten minutes, short and of a kibibyte.
        let apart = Duration::from_secs(1) / 240;
        for bytes in [6, 40, 1024] {
            assert!(lasts(240 * 600, bytes, apart).await, "{bytes}");
        }
    }

    #[tokio::test]
    async fn what_is_kept_with_a_connection_goes_with_it() {
        let (_other, stream) = duplex(64);
        let stream = Metered::later(stream);
        let place = Arc::new(());
        stream.switch().keep(Arc::clone(&place));
        assert_eq!(Arc::strong_count(&place), 2);
        drop(stream);
        assert_eq!(Arc::strong_count(&place), 1);
    }

    #[tokio::test]
    async fn writing_and_the_end_pass_through() {
        let (mut other, stream) = duplex(64);
        let mut stream = Metered::new(stream, Pace::new(1, 1));
        stream.write_all(b"hello").await.unwrap();
        stream.shutdown().await.unwrap();
        let mut heard = Vec::new();
        other.read_to_end(&mut heard).await.unwrap();
        assert_eq!(heard, b"hello");
        drop(other);
        assert_eq!(stream.read(&mut [0; 8]).await.unwrap(), 0);
    }
}
