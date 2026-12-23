//! A seat's own connection, once for each call of the table.

use crate::{SeatEvent, SeatHeard};
use baylee_party_guest::{Connection, Inside, Outside, enter};
use baylee_party_wire::opening::Place;
use futures_util::{SinkExt as _, StreamExt as _};
use std::net::SocketAddr;
use std::ops::ControlFlow;
use tokio::runtime::Handle;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

/// How many frames may wait for the network. A table says little.
const WAITING: usize = 256;

/// How the table reaches the game, as often as it has to.
#[derive(Debug)]
pub(crate) struct SeatCall {
    pub address: SocketAddr,
    pub inside: Inside,
    pub place: Place,
    /// The worker's. Nothing answers once the player has left the party.
    pub runtime: Handle,
}

/// What the table says to the game.
#[derive(Debug)]
pub(crate) struct SeatLine(mpsc::Sender<Vec<u8>>);

impl SeatCall {
    pub fn connect(&self, heard: SeatHeard) -> SeatLine {
        let (line, said) = mpsc::channel(WAITING);
        let (address, inside, place) = (self.address, self.inside.clone(), self.place);
        self.runtime.spawn(async move {
            let last = match enter(address, &inside, place).await {
                Ok(connection) => {
                    if heard(SeatEvent::Opened).is_continue() {
                        play(connection, said, &heard).await;
                    }
                    SeatEvent::Closed
                }
                // The game is over, or the chair is the house's now.
                Err(Outside::NoSeat | Outside::Unknown) => SeatEvent::Gone,
                Err(_) => SeatEvent::Closed,
            };
            let _ = heard(last);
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
async fn play(mut connection: Connection, mut said: mpsc::Receiver<Vec<u8>>, heard: &SeatHeard) {
    loop {
        tokio::select! {
            frame = said.recv() => {
                let Some(frame) = frame else { break };
                if connection.send(Message::Binary(frame.into())).await.is_err() {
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
    let _ = connection.close(None).await;
}
