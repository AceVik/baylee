//! A seat's own connection, once for each call of the table.

use crate::{SeatEvent, SeatHeard};
use baylee_party_guest::{Connection, Inside, Outside, enter};
use baylee_party_wire::opening::Place;
use futures_util::{SinkExt as _, StreamExt as _};
use std::net::SocketAddr;
use std::ops::ControlFlow;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;

/// How many frames may wait for the network. A table says little.
const WAITING: usize = 256;
/// How long the network may take one frame. Then the line is as good as cut.
const SENT: Duration = Duration::from_secs(10);

/// How the table reaches the game, as often as it has to.
#[derive(Debug)]
pub(crate) struct SeatCall {
    pub address: SocketAddr,
    pub inside: Inside,
    pub place: Place,
    /// The worker's.
    pub runtime: Handle,
}

/// What the table says to the game.
#[derive(Debug)]
pub(crate) struct SeatLine(mpsc::Sender<Vec<u8>>);

/// Says how a connection ended, whatever ends it. The worker's runtime drops what it
/// ran, or never runs it, once the player is out of the party: then the seat is gone.
struct Last {
    heard: SeatHeard,
    may_call_again: bool,
}

impl Last {
    fn closed(mut self) {
        self.may_call_again = true;
    }
}

impl Drop for Last {
    fn drop(&mut self) {
        let event = if self.may_call_again {
            SeatEvent::Closed
        } else {
            SeatEvent::Gone
        };
        let _ = (self.heard)(event);
    }
}

impl SeatCall {
    pub fn connect(&self, heard: SeatHeard) -> SeatLine {
        let (line, said) = mpsc::channel(WAITING);
        let (address, inside, place) = (self.address, self.inside.clone(), self.place);
        let mut last = Last {
            heard,
            may_call_again: false,
        };
        self.runtime.spawn(async move {
            match enter(address, &inside, place).await {
                Ok(connection) => {
                    if (last.heard)(SeatEvent::Opened).is_continue() {
                        play(connection, said, &mut last.heard).await;
                    }
                }
                // The game is over, or the chair is the house's now.
                Err(Outside::NoSeat | Outside::Unknown) => return,
                Err(_) => {}
            }
            last.closed();
        });
        SeatLine(line)
    }
}

impl SeatLine {
    /// Without waiting. `false`: the connection is gone, or takes nothing more.
    pub fn send(&self, frame: Vec<u8>) -> bool {
        self.0.try_send(frame).is_ok()
    }
}

/// Until either end is gone.
async fn play(
    mut connection: Connection,
    mut said: mpsc::Receiver<Vec<u8>>,
    heard: &mut SeatHeard,
) {
    loop {
        tokio::select! {
            frame = said.recv() => {
                let Some(frame) = frame else { break };
                let sent = timeout(SENT, connection.send(Message::Binary(frame.into()))).await;
                if !matches!(sent, Ok(Ok(()))) {
                    return;
                }
            }
            frame = connection.next() => match frame {
                Some(Ok(Message::Binary(frame))) => {
                    if let ControlFlow::Break(()) = heard(SeatEvent::Frame(frame.into())) {
                        break;
                    }
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                // The library answers a ping itself, and a seat has no text.
                Some(Ok(_)) => {}
            }
        }
    }
    let _ = timeout(SENT, connection.close(None)).await;
}
