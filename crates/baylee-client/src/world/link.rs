//! Reuse Baylee's TLS policy and bounded, cancellable socket queues. A link
//! owns its receiver, so changing account or dropping a visit revokes it.

use crate::transport::{self, WsReceiver, WsSender};
use baylee_world_client_core::ConnectionFailure;
use baylee_world_protocol::{Command, Event, MAX_CLIENT, MAX_FRAME, VERSION};
use ewebsock::{WsEvent, WsMessage};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use zeroize::Zeroizing;

const FIRST_VIEW: Duration = Duration::from_secs(20);
// The gateway sends pings every 10 seconds, even in an empty zone.
const IDLE: Duration = Duration::from_secs(35);

/// Diagnostics consist of local categories only. A server's error, URL,
/// malformed JSON or authorization header must never be logged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Fault {
    Unreachable,
    Invalid,
    Silent,
    Refused(ConnectionFailure),
    Expired(baylee_client_core::Phrase),
}

impl Fault {
    fn upgrade(status: u16) -> Self {
        Self::Refused(match status {
            401 => ConnectionFailure::Unauthorized,
            403 => ConnectionFailure::Forbidden,
            409 => ConnectionFailure::Incompatible,
            429 => ConnectionFailure::Busy,
            503 => ConnectionFailure::Unavailable,
            _ => return Self::Unreachable,
        })
    }
}

pub(super) struct Link {
    sender: WsSender,
    receiver: WsReceiver,
    rejected: Arc<OnceLock<u16>>,
    deadline: Duration,
    projected: bool,
}

impl Link {
    pub(super) fn open(gateway: &str, token: &str, now: Duration) -> Result<Self, Fault> {
        let base = crate::net::ws_base(gateway);
        let rejected = Arc::new(OnceLock::new());
        let (sender, receiver) = transport::ws_connect_with_bearer_status(
            format!("{base}/world/ws?version={VERSION}"),
            Zeroizing::new(format!("Bearer {token}")),
            ewebsock::Options {
                max_incoming_frame_size: MAX_FRAME,
                ..ewebsock::Options::default()
            },
            Arc::clone(&rejected),
        )
        .map_err(|_| Fault::Unreachable)?;
        Ok(Self {
            sender,
            receiver,
            rejected,
            deadline: now + FIRST_VIEW,
            projected: false,
        })
    }

    pub(super) fn receive(
        &mut self,
        now: Duration,
        mut apply: impl FnMut(Event),
    ) -> Result<(), Fault> {
        let mut budget = 8 * MAX_FRAME;
        for event in transport::drain_socket(&self.receiver) {
            match event {
                WsEvent::Opened | WsEvent::Message(WsMessage::Ping(_) | WsMessage::Pong(_)) => {}
                WsEvent::Message(WsMessage::Binary(bytes)) => {
                    budget = budget.checked_sub(bytes.len()).ok_or(Fault::Invalid)?;
                    let event = decode(&bytes)?;
                    match &event {
                        Event::Create | Event::Roster(_) | Event::View(_) => self.projected = true,
                        Event::Notice(_) => {}
                        _ if !self.projected => return Err(Fault::Invalid),
                        _ => {}
                    }
                    apply(event);
                }
                WsEvent::Message(_) => return Err(Fault::Invalid),
                WsEvent::Error(message) => {
                    if let Some(&status) = self.rejected.get() {
                        return Err(Fault::upgrade(status));
                    }
                    if let Some(reason) = baylee_client_core::refusal::of_socket_error(&message)
                        .as_ref()
                        .and_then(baylee_client_core::refusal::ends_the_session)
                    {
                        return Err(Fault::Expired(reason));
                    }
                    return Err(Fault::Unreachable);
                }
                WsEvent::Closed => return Err(Fault::Unreachable),
            }
            if self.projected {
                self.deadline = now + IDLE;
            }
        }
        if now >= self.deadline {
            return Err(Fault::Silent);
        }
        Ok(())
    }

    pub(super) fn send(&mut self, command: &Command) -> Result<(), Fault> {
        if !self.projected {
            return Err(Fault::Unreachable);
        }
        let bytes = baylee_world_protocol::wire::encode(command).map_err(|_| Fault::Invalid)?;
        if bytes.len() > MAX_CLIENT {
            return Err(Fault::Invalid);
        }
        self.sender.send(WsMessage::Binary(bytes));
        Ok(())
    }
}

pub(super) fn decode(bytes: &[u8]) -> Result<Event, Fault> {
    if bytes.len() > MAX_FRAME {
        return Err(Fault::Invalid);
    }
    baylee_world_protocol::wire::decode::<Event>(bytes)
        .ok()
        .filter(Event::valid)
        .ok_or(Fault::Invalid)
}
