//! The envelopes this process builds for the gateway.

use super::{Envelope, v1};

/// Wraps a player-facing envelope for the seat it belongs to.
#[must_use]
pub fn seat_frame(seat: u8, envelope: &Envelope) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::SeatFrame(v1::SeatFrame {
            seat: u32::from(seat),
            envelope: prost::Message::encode_to_vec(envelope).into(),
        })),
    }
}

/// Wraps one shared player-facing envelope for several seats, encoding the
/// inner envelope once and sharing the [`bytes::Bytes`] buffer across them.
pub(crate) fn seat_frames<'a>(
    seats: impl IntoIterator<Item = u8> + 'a,
    envelope: &Envelope,
) -> impl Iterator<Item = Envelope> + 'a {
    let encoded: prost::bytes::Bytes = prost::Message::encode_to_vec(envelope).into();
    seats.into_iter().map(move |seat| Envelope {
        msg: Some(v1::envelope::Msg::SeatFrame(v1::SeatFrame {
            seat: u32::from(seat),
            envelope: encoded.clone(),
        })),
    })
}

/// One frame for every spectator of the game
/// (`docs/protocol/watching.md` §"Spectators (protocol 26)"): the
/// gateway hands it to each watching socket.
#[must_use]
pub fn spectator_frame(envelope: &Envelope) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::SpectatorFrame(v1::SpectatorFrame {
            envelope: prost::Message::encode_to_vec(envelope).into(),
            unseen: false,
        })),
    }
}

/// One frame for the watchers nobody is told of alone (`SpectatorFrame.unseen`): what
/// brings one of them up to the stream, and all they are sent while no
/// spectator is counted.
#[must_use]
pub fn unseen_frame(envelope: &Envelope) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::SpectatorFrame(v1::SpectatorFrame {
            envelope: prost::Message::encode_to_vec(envelope).into(),
            unseen: true,
        })),
    }
}

/// One frame for the administrators who follow the game unseen and asked for
/// everything. It carries hidden cards, so it is no `SpectatorFrame`: a gateway
/// that does not know it hands it to nobody.
#[must_use]
pub(crate) fn administrator_frame(envelope: &Envelope) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::AdministratorFrame(
            v1::AdministratorFrame {
                envelope: prost::Message::encode_to_vec(envelope).into(),
            },
        )),
    }
}

/// Tells a seat how many people watch its table.
#[must_use]
pub fn spectators(count: u32) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::Spectators(v1::Spectators { count })),
    }
}

/// The table is open (#256).
#[must_use]
pub fn curtain() -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::Curtain(v1::Curtain {})),
    }
}

/// An error a seat may be shown.
pub(crate) fn error(message: &str) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::Error(v1::Error {
            code: 1,
            message: message.to_string(),
        })),
    }
}

/// A `GameEnded` that says why.
pub(crate) fn ended(game_id: &str, reason: &str) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::GameEnded(v1::GameEnded {
            game_id: game_id.to_string(),
            winners: Vec::new(),
            reason: reason.to_string(),
            turn: 0,
            challenge: None,
            final_life: Vec::new(),
            eliminated: Vec::new(),
        })),
    }
}
