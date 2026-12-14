//! Non-blocking, bounded links. Charge the serialized frame until the socket
//! write finishes. A slow player must never hold up the whole realm.
use axum::extract::ws::Utf8Bytes;
use baylee_world_protocol::MAX_FRAME;
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc};

pub(super) struct Packet {
    pub text: Utf8Bytes,
    _charge: OwnedSemaphorePermit,
}

pub(super) type Inbox = mpsc::Receiver<Packet>;

pub(super) struct Queue {
    tx: mpsc::Sender<Packet>,
    bytes: Arc<Semaphore>,
}

/// Both the queue slot and the encoded departure are reserved before admission.
/// A full queue can turn away the next command but can never swallow a departure.
pub(super) struct Departure(mpsc::OwnedPermit<Packet>, Packet);

impl Departure {
    pub fn send(self) {
        self.0.send(self.1);
    }
}

impl Queue {
    pub fn channel(slots: usize, bytes: usize) -> (Self, Inbox) {
        let (tx, rx) = mpsc::channel(slots);
        (
            Self {
                tx,
                bytes: Arc::new(Semaphore::new(bytes)),
            },
            rx,
        )
    }

    fn encode(&self, value: &impl Serialize) -> Option<Packet> {
        let text = serde_json::to_string(value).ok()?;
        if text.len() > MAX_FRAME {
            return None;
        }
        let charge = Arc::clone(&self.bytes)
            .try_acquire_many_owned(u32::try_from(text.len()).ok()?)
            .ok()?;
        Some(Packet {
            text: text.into(),
            _charge: charge,
        })
    }

    pub fn send(&self, value: &impl Serialize) -> bool {
        let Ok(slot) = self.tx.try_reserve() else {
            return false;
        };
        let Some(packet) = self.encode(value) else {
            return false;
        };
        slot.send(packet);
        true
    }

    pub fn departure(&self, value: &impl Serialize) -> Option<Departure> {
        let permit = self.tx.clone().try_reserve_owned().ok()?;
        Some(Departure(permit, self.encode(value)?))
    }

    pub async fn closed(&self) {
        self.tx.closed().await;
    }
}
