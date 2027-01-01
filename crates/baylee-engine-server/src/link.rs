//! The way out of an engine's loop over its link to the gateway: the program's,
//! and that of a test which plays the engine's part.

use crate::{EngineRunner, recording};
use baylee_engine::engine::LoopDetection;
use baylee_gamehost::session::SessionRegistry;
use baylee_protocol::v1::Envelope;
use futures_util::SinkExt as _;
use prost::Message as _;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::{Error, Message};

/// Sends `batch` as one: every message is written before the socket is flushed.
///
/// # Errors
/// The socket's.
pub async fn send_batch<S>(ws: &mut WebSocketStream<S>, batch: &[Envelope]) -> Result<(), Error>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    if batch.is_empty() {
        return Ok(());
    }
    for envelope in batch {
        ws.feed(Message::Binary(envelope.encode_to_vec().into()))
            .await?;
    }
    ws.flush().await
}

/// Sends what a call of `runner` returned and, behind it, what that call leaves
/// the administrators to be told (`docs/protocol/watching.md` §"What the
/// administrator sees"). An engine's loop has no other way out, so none can send
/// the first and forget the second.
///
/// Two batches: what the seats, the spectators and the record are told goes out
/// before anything is built for an administrator, and waits for none of it.
///
/// # Errors
/// The socket's.
pub async fn deliver<S, D, R, T>(
    ws: &mut WebSocketStream<S>,
    runner: &mut EngineRunner<D, R, T>,
    told: &[Envelope],
) -> Result<(), Error>
where
    S: AsyncRead + AsyncWrite + Unpin,
    D: LoopDetection,
    R: SessionRegistry,
    T: recording::Transport,
{
    send_batch(ws, told).await?;
    let mut extra = runner.administrators_frames();
    if let Some(progress) = runner.public_progress() {
        extra.push(Envelope {
            msg: Some(baylee_protocol::v1::envelope::Msg::GameProgress(progress)),
        });
    }
    send_batch(ws, &extra).await
}
