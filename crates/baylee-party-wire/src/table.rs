//! What the party program and a table's engine say over the private pipe
//! between them.
//!
//! The engine knows the cards and the rules; the party program knows who is
//! connected and never opens a player's frame. So a message is one byte of
//! kind, then either JSON or a seat and the frame as it came:
//!
//! | Byte | Rest |
//! | --- | --- |
//! | 1 | JSON: [`ToTable`] one way, [`FromTable`] the other |
//! | 2 | the seat in one byte, then a frame from or for that seat |
//! | 3 | a piece of the game's record (engine to party only) |
//! | 4 | `baylee_worker::BUSY` or `IDLE`, around every piece of work (engine to party only) |
//!
//! The first message each way says which engine it is or expects
//! ([`ToTable::Hello`], [`FromTable::Hello`]). The engine reads decks for the table while people
//! gather, deals once, plays, and ends. When the pipe closes it ends too.

use crate::Broken;
use crate::limits::TABLE_FRAME_BYTES;
use crate::room::{Refusal, SentDeck};
use baylee_cardtext::DeckWarning;
use baylee_core::preset::{AIProfile, RoomSetup};
use baylee_protocol::execution::{Identity, Variant};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The longest message in either direction.
pub const MESSAGE_BYTES: usize = TABLE_FRAME_BYTES + 2;

/// Which engine this is, or which the party program expects. Not a release: a
/// release may take over an earlier one's engine when nothing in it changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Engine {
    /// `baylee_view::VIEW_VERSION`.
    pub view: u32,
    /// The protocol, the build, its rules, its cards and its house.
    pub execution: Identity,
}

impl Engine {
    /// The engine of `build` and `revision` (`baylee_build::engine`).
    #[must_use]
    pub fn new(view: u32, (build, revision): (&str, &str)) -> Self {
        Self {
            view,
            execution: Identity::native(
                Variant::Standard,
                build,
                revision,
                u32::from(AIProfile::GENERATION),
            ),
        }
    }
}

/// To the engine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ToTable {
    /// The engine the party program expects. The first message.
    Hello(Engine),
    /// Read a deck and keep it under a number. It was measured
    /// ([`SentDeck::measured`]); the engine measures it again, because it is
    /// what expands it.
    Read {
        /// The number, new for each deck.
        deck: u32,
        /// The deck.
        sent: Box<SentDeck>,
    },
    /// Forget a deck.
    Forget {
        /// Its number.
        deck: u32,
    },
    /// Say what is wrong with the decks at a table of these settings.
    Judge {
        /// Given back in the answer.
        round: u32,
        /// The chairs in seat order.
        chairs: Vec<Judged>,
        /// The table's settings.
        setup: Box<RoomSetup>,
        /// The chair whose deck's format the table plays when the settings
        /// name none.
        lead: Option<u8>,
    },
    /// Deal. Once.
    Start(Box<Start>),
    /// Somebody connected to a seat.
    Attached {
        /// Which.
        seat: u8,
    },
    /// Nobody is connected to a seat any more.
    Detached {
        /// Which.
        seat: u8,
        /// Whether the house is to play it from now on.
        left: bool,
    },
}

/// One chair to judge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Judged {
    /// Its deck, if one is read.
    pub deck: Option<u32>,
    /// Its team.
    pub team: Option<u8>,
}

/// A game to deal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    /// The game's id: the table's.
    pub game: Uuid,
    /// The chairs in seat order, none empty.
    pub chairs: Vec<Seated>,
    /// The table's settings.
    pub setup: RoomSetup,
}

/// Who plays a chair, with what.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seated {
    /// A deck that was read.
    pub deck: u32,
    /// Who.
    pub player: Player,
    /// The team.
    pub team: Option<u8>,
}

/// Who plays a chair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Player {
    /// Somebody at the party, by name.
    Person(String),
    /// The house, at this level.
    House(String),
}

/// From the engine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum FromTable {
    /// The engine it is. The first message; it ends by itself when it is
    /// another than expected.
    Hello(Engine),
    /// The deck is read and kept.
    Read {
        /// Its number.
        deck: u32,
        /// How many cards its main deck has.
        cards: u32,
    },
    /// The deck is none that can be played, and is not kept.
    Unread {
        /// Its number.
        deck: u32,
        /// Why.
        why: Refusal,
    },
    /// What is wrong with each chair's deck.
    Judged {
        /// The question's.
        round: u32,
        /// One a chair.
        warnings: Vec<Option<DeckWarning>>,
    },
    /// The game is dealt; seats may connect.
    Dealt,
    /// It could not be. The engine takes another [`ToTable::Start`].
    NotDealt {
        /// Why.
        why: Refusal,
    },
    /// The game ended, and its record is complete.
    Over,
}

/// One message of the pipe, taken apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message<T> {
    /// Something said.
    Said(T),
    /// A frame from or for a seat, as it came.
    Frame {
        /// Which seat.
        seat: u8,
        /// The frame.
        frame: Vec<u8>,
    },
    /// A piece of the record.
    Record(Vec<u8>),
    /// The engine began or finished a piece of work: what its owner holds its
    /// time against.
    Work(u8),
}

impl<T: Serialize> Message<T> {
    /// The bytes for the pipe, without the length in front.
    ///
    /// # Errors
    /// [`Broken`] for a message past [`MESSAGE_BYTES`].
    pub fn write(&self) -> Result<Vec<u8>, Broken> {
        let mut out = Vec::new();
        match self {
            Self::Said(said) => {
                out.push(1);
                serde_json::to_writer(&mut out, said).map_err(|_| Broken)?;
            }
            Self::Frame { seat, frame } => {
                out.reserve(2 + frame.len());
                out.extend_from_slice(&[2, *seat]);
                out.extend_from_slice(frame);
            }
            Self::Record(piece) => {
                out.push(3);
                out.extend_from_slice(piece);
            }
            Self::Work(marker) => out.extend_from_slice(&[4, *marker]),
        }
        if out.len() > MESSAGE_BYTES {
            return Err(Broken);
        }
        Ok(out)
    }
}

impl<T: serde::de::DeserializeOwned> Message<T> {
    /// Reads one.
    ///
    /// # Errors
    /// [`Broken`] for anything else.
    pub fn read(mut bytes: Vec<u8>) -> Result<Self, Broken> {
        if bytes.len() > MESSAGE_BYTES {
            return Err(Broken);
        }
        match bytes.first() {
            Some(1) => serde_json::from_slice(&bytes[1..])
                .map(Self::Said)
                .map_err(|_| Broken),
            Some(2) if bytes.len() >= 2 => {
                let seat = bytes[1];
                bytes.drain(..2);
                Ok(Self::Frame { seat, frame: bytes })
            }
            Some(3) => {
                bytes.remove(0);
                Ok(Self::Record(bytes))
            }
            Some(4) if bytes.len() == 2 => Ok(Self::Work(bytes[1])),
            _ => Err(Broken),
        }
    }
}
