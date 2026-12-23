//! A connection that is read at a set pace, measured in bytes.
//!
//! It goes beneath whatever reads frames out of a stream, so that everything
//! that arrives counts, of whatever kind it is. Whoever sends more is not hung
//! up on: they are read later, and the network makes them wait.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, ready};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::{Instant, Sleep, sleep_until};

/// How fast somebody may send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    /// What one byte takes, to the nanosecond.
    byte: Duration,
    /// How far ahead of that they may be.
    ahead: Duration,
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
        let Some(byte) = Duration::from_secs(1).checked_div(kib_a_second * 1024) else {
            unreachable!()
        };
        Self {
            byte,
            ahead: byte.saturating_mul(kib_at_once * 1024),
        }
    }
}

/// Starts the measuring of a connection that began without it, for whoever
/// learns only later what is spoken on it.
#[derive(Clone, Debug)]
pub struct Switch(Arc<AtomicBool>);

impl Switch {
    /// Measures from the next read on, for as long as the connection lasts.
    pub fn on(&self) {
        self.0.store(true, Ordering::Release);
    }
}

/// A stream that is written as it is and read at a [`Pace`].
#[derive(Debug)]
pub struct Metered<S> {
    stream: S,
    pace: Pace,
    switch: Switch,
    /// When everything read so far would have been sent at that pace.
    paid: Instant,
    /// Nothing is read before this.
    pause: Pin<Box<Sleep>>,
}

impl<S> Metered<S> {
    /// Measures from now on. Needs a runtime with a clock.
    pub fn new(stream: S, pace: Pace) -> Self {
        let metered = Self::later(stream, pace);
        metered.switch.on();
        metered
    }

    /// Read as it comes until its [`Switch`] is on. Needs a runtime with a
    /// clock.
    pub fn later(stream: S, pace: Pace) -> Self {
        let now = Instant::now();
        Self {
            stream,
            pace,
            switch: Switch(Arc::default()),
            paid: now,
            pause: Box::pin(sleep_until(now)),
        }
    }

    /// What starts the measuring.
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
        if !this.switch.0.load(Ordering::Acquire) {
            return Pin::new(&mut this.stream).poll_read(context, into);
        }
        ready!(this.pause.as_mut().poll(context));
        let before = into.filled().len();
        ready!(Pin::new(&mut this.stream).poll_read(context, into))?;
        let read = u32::try_from(into.filled().len() - before).unwrap_or(u32::MAX);
        let now = Instant::now();
        this.paid = this.paid.max(now) + this.pace.byte.saturating_mul(read);
        if this.paid > now + this.pace.ahead {
            this.pause.as_mut().reset(this.paid - this.pace.ahead);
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

    #[tokio::test(start_paused = true)]
    async fn nothing_is_measured_before_the_switch_is_on() {
        let (mut sender, stream) = duplex(64 * 1024);
        tokio::spawn(async move { while sender.write_all(&[0; 4096]).await.is_ok() {} });
        let mut stream = Metered::later(stream, Pace::new(256, 2048));
        let mut started = Instant::now();
        let mut before = vec![0; 40 * 256 * 1024];
        stream.read_exact(&mut before).await.unwrap();
        assert!(started.elapsed() < Duration::from_millis(100));
        stream.switch().on();
        started = Instant::now();
        let mut after = vec![0; (2048 + 4 * 256) * 1024];
        stream.read_exact(&mut after).await.unwrap();
        let took = started.elapsed().as_secs_f64();
        assert!((3.5..4.5).contains(&took), "{took}");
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
