//! What an administrator who follows a game unseen is sent beside the public
//! stream (`docs/protocol/watching.md` §"What the administrator sees"):
//! hidden cards.
//!
//! They go out on a channel of their own, as a [`Hidden`], which only
//! [`super::unseen`] turns into a message: every other channel of a game carries
//! plain bytes, so a line that handed these to a seat or a spectator would not
//! compile. The engine's other frames are looked at for them as well
//! ([`for_the_table`]), since what an engine puts into those the gateway only
//! hands on.

use crate::Message;
use bytes::Bytes;
use tokio::sync::broadcast;

/// How many frames may wait for a watcher before they have fallen behind. One
/// goes out when a card moves, and holds up to every library of the table.
const DEPTH: usize = 16;

/// One frame of hidden cards. It says so when it is printed and no more.
#[derive(Clone)]
pub(crate) struct Hidden(Bytes);

impl std::fmt::Debug for Hidden {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Hidden(..)")
    }
}

impl Hidden {
    /// The engine's frame for the administrators; `None` when it is anything
    /// but their table.
    pub(crate) fn of(frame: Bytes) -> Option<Self> {
        baylee_protocol::is_administrator_table(&frame).then_some(Self(frame))
    }

    /// What goes to an administrator's socket.
    pub(super) fn into_message(self) -> Message {
        Message::Binary(self.0)
    }
}

/// The channel only the sockets of administrators listen to.
pub(crate) fn outbox() -> broadcast::Sender<Hidden> {
    broadcast::channel(DEPTH).0
}

/// A frame an engine addressed to a seat or to the public stream, unless it is
/// an administrator's table. No engine sends one there; if one ever does, the
/// frame goes to nobody and the log says so, naming the game and no card.
pub(crate) fn for_the_table(game_id: &str, frame: Bytes) -> Option<Bytes> {
    if baylee_protocol::is_administrator_table(&frame) {
        tracing::error!(game_id, "an engine sent hidden cards to the table; dropped");
        return None;
    }
    Some(frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_protocol::v1::{self, envelope::Msg};
    use prost::Message as _;

    fn bytes(msg: Msg) -> Bytes {
        v1::Envelope { msg: Some(msg) }.encode_to_vec().into()
    }

    #[test]
    fn hidden_cards_go_to_administrators_and_nothing_else_does() {
        let table = bytes(Msg::AdministratorTable(v1::AdministratorTable {
            layout: 1,
            frame: b"a hidden name".to_vec(),
        }));
        assert_eq!(for_the_table("g", table.clone()), None);
        let hidden = Hidden::of(table.clone()).expect("theirs");
        assert_eq!(format!("{hidden:?}"), "Hidden(..)");
        assert_eq!(hidden.into_message(), Message::Binary(table));

        let public = bytes(Msg::StateDelta(v1::StateDelta::default()));
        assert!(Hidden::of(public.clone()).is_none());
        assert_eq!(for_the_table("g", public.clone()), Some(public));
    }
}
