//! A seat at a LAN party. The party's own page got this player in and holds their pass;
//! a table only calls, and calls again.

use super::{Link, NetworkHost, SeatTicket, Sender};
use crate::transport::WsReceiver;
use baylee_core::ids::PlayerId;
use baylee_party_client::{LanTable, SeatEvent};
use ewebsock::{WsEvent, WsMessage};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) struct Party {
    table: LanTable,
    /// Set once there is no such seat any more, for good.
    gone: Arc<AtomicBool>,
}

impl Party {
    pub(super) fn connect(&self) -> Link {
        let (receiver, publish) = WsReceiver::new();
        let gone = Arc::clone(&self.gone);
        let line = self.table.connect(Box::new(move |event| {
            publish(match event {
                SeatEvent::Opened => WsEvent::Opened,
                SeatEvent::Frame(frame) => WsEvent::Message(WsMessage::Binary(frame)),
                SeatEvent::Closed => WsEvent::Closed,
                SeatEvent::Gone => {
                    gone.store(true, Ordering::Release);
                    WsEvent::Closed
                }
            })
        }));
        Link {
            sender: Sender::Party(line),
            receiver,
        }
    }

    pub(super) fn is_gone(&self) -> bool {
        self.gone.load(Ordering::Acquire)
    }
}

impl NetworkHost {
    /// Connects to a game at a LAN party.
    #[must_use]
    pub fn party(table: LanTable) -> Self {
        let ticket = SeatTicket {
            gateway: String::new(),
            game_id: table.table.to_string(),
            seat: PlayerId::new(table.seat),
            seat_token: String::new(),
            watch: false,
        };
        let party = Party {
            table,
            gone: Arc::default(),
        };
        let mut host = Self::new(ticket, None);
        host.link = std::sync::Mutex::new(Some(party.connect()));
        host.party = Some(party);
        host
    }
}
