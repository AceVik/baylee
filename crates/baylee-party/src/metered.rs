//! A connection read no faster than a client of ours writes.
//!
//! Counting messages is not enough: a WebSocket message can come in any number
//! of pieces, and empty ones without an end never make a message to count. So
//! the bytes are measured beneath it. Whoever sends more is not hung up on but
//! read later, and the network makes them wait.

use baylee_protocol::seatrate::{KIB_BURST, KIB_RATE};
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::{Instant, Sleep, sleep_until};

/// What one byte takes, to the nanosecond.
const BYTE: Duration = Duration::from_secs(1).checked_div(KIB_RATE * 1024).unwrap();

/// How far ahead of that somebody may be.
const AHEAD: Duration = BYTE.checked_mul(KIB_BURST * 1024).unwrap();

/// A stream that is written as it is and read at a client's pace.
pub(crate) struct Metered<S> {
    stream: S,
    /// When everything read so far would have been sent at that pace.
    paid: Instant,
    /// Nothing is read before this.
    pause: Pin<Box<Sleep>>,
}

impl<S> Metered<S> {
    pub fn new(stream: S) -> Self {
        let now = Instant::now();
        Self {
            stream,
            paid: now,
            pause: Box::pin(sleep_until(now)),
        }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Metered<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        into: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = &mut *self;
        ready!(this.pause.as_mut().poll(context));
        let before = into.filled().len();
        ready!(Pin::new(&mut this.stream).poll_read(context, into))?;
        let read = u32::try_from(into.filled().len() - before).unwrap_or(u32::MAX);
        let now = Instant::now();
        this.paid = this.paid.max(now) + BYTE * read;
        if this.paid > now + AHEAD {
            this.pause.as_mut().reset(this.paid - AHEAD);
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
    async fn a_burst_passes_at_once_and_a_flood_at_the_pace() {
        let (mut sender, stream) = duplex(64 * 1024);
        tokio::spawn(async move { while sender.write_all(&[0; 4096]).await.is_ok() {} });
        let mut stream = Metered::new(stream);
        let started = Instant::now();
        let mut burst = vec![0; KIB_BURST as usize * 1024];
        stream.read_exact(&mut burst).await.unwrap();
        assert!(started.elapsed() < Duration::from_millis(100));
        let mut flood = vec![0; 10 * KIB_RATE as usize * 1024];
        stream.read_exact(&mut flood).await.unwrap();
        let took = started.elapsed().as_secs_f64();
        assert!((9.0..11.0).contains(&took), "{took}");
    }
}
