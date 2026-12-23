//! Whole messages over the private pipes, a length in front of each.

use crate::queue::Queue;
use std::io;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};

/// Reads one message of at most `limit` bytes. The pipe's end is an error.
pub(crate) async fn read(pipe: &mut (impl AsyncRead + Unpin), limit: usize) -> io::Result<Vec<u8>> {
    let mut length = [0; 4];
    pipe.read_exact(&mut length).await?;
    let mut message = vec![0; baylee_worker::frame::length(length, limit)?];
    pipe.read_exact(&mut message).await?;
    Ok(message)
}

/// Writes one message.
pub(crate) async fn write(pipe: &mut (impl AsyncWrite + Unpin), message: &[u8]) -> io::Result<()> {
    let length = u32::try_from(message.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
    pipe.write_all(&length.to_be_bytes()).await?;
    pipe.write_all(message).await?;
    pipe.flush().await
}

/// Writes what comes out of `queue` until it ends or the pipe does.
pub(crate) async fn pour(queue: Queue, mut pipe: impl AsyncWrite + Unpin) -> io::Result<()> {
    while let Some(message) = queue.next().await {
        if let Err(broken) = write(&mut pipe, &message).await {
            // Whoever fills it learns that nobody reads any more.
            queue.finish();
            return Err(broken);
        }
    }
    Ok(())
}
