//! The party's room: a guest's requests, and the party as everybody sees it.
//!
//! JSON in WebSocket text frames, after [`Reply::Come`](crate::opening::Reply)
//! to [`Place::Room`](crate::opening::Place). A guest sends [`Request`]s; each is
//! answered by one [`Tell::Done`] or [`Tell::Refused`] with its number. Whenever
//! anything changes, everybody gets the whole party again ([`Tell::Party`]), so
//! a client keeps the last one and nothing else. The first message is always a
//! [`Tell::Party`]; the last is a [`Tell::Bye`] when the host ends it on purpose.
//!
//! A guest can only ever speak for themselves. What the host arranges is
//! [`crate::host::Order`] and does not travel here.

use crate::limits::{ASK_BYTES, CHAIRS, PEOPLE, TABLES, TELL_BYTES};
use crate::{Broken, text};
use baylee_cardtext::DeckWarning;
use baylee_core::decklimits::{self, Oversize};
use baylee_core::preset::RoomSetup;
use baylee_protocol::seating::{SeatCommand, SeatLayout, TeamNames};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The most findings of one deck that are passed on or shown.
const MAX_PROBLEMS: usize = 500;

/// The longest key of a house level.
const LEVEL: usize = 24;

/// One thing a guest asks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// The guest's own count, given back in the answer.
    pub id: u32,
    /// What.
    pub ask: Ask,
}

/// What a guest may ask. The table is one from the last [`PartyView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Ask {
    /// Take an empty chair. Somebody who sits at that table already asks for
    /// another chair with [`Ask::Places`].
    Sit {
        /// The table.
        table: Uuid,
        /// The chair, from zero.
        chair: u8,
    },
    /// Leave one's chair. In a running game that is for good: the house plays on.
    Stand {
        /// The table.
        table: Uuid,
    },
    /// Play this deck in one's chair. Answered once the deck is read: until
    /// then the chair shows [`DeckState::Checking`]. Takes back one's ready.
    Deck {
        /// The table.
        table: Uuid,
        /// The deck, whole.
        deck: Box<SentDeck>,
    },
    /// Ready to begin, or not yet.
    Ready {
        /// The table.
        table: Uuid,
        /// Which.
        ready: bool,
    },
    /// Change places by the shared seating rules (`baylee_protocol::seating`).
    Places {
        /// The table.
        table: Uuid,
        /// The choice, against the arrangement last seen.
        command: SeatCommand,
    },
}

/// A deck as it travels to the host: the rows and nothing private. A note never
/// does, whoever fills this in: it is left out as the deck is written, and again as
/// it is read ([`bare`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentDeck {
    /// Its name, shown to the table.
    pub name: String,
    /// Its format, shown to the table; empty for none.
    pub format: String,
    /// The main deck, commanders included, one row a card
    /// (`docs/play/deck-format.md`).
    #[serde(with = "bare")]
    pub cards: Vec<String>,
    /// The sideboard, in the same form.
    #[serde(with = "bare")]
    pub sideboard: Vec<String>,
    /// The commanders by name.
    #[serde(with = "bare")]
    pub commanders: Vec<String>,
}

/// Rows without their notes, which are the player's own business.
mod bare {
    use serde::{Deserialize as _, Deserializer, Serializer};

    /// Everything from the first `#` on is left out. A note begins with one
    /// (`NOTE_FENCE` in `baylee_core::deckrow`), and no card's name has any.
    fn bare(row: &str) -> &str {
        row.split_once('#').map_or(row, |(row, _)| row.trim_end())
    }

    pub fn serialize<S: Serializer>(rows: &[String], to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(rows.iter().map(|row| bare(row)))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<String>, D::Error> {
        let rows = Vec::<String>::deserialize(from)?;
        Ok(rows.iter().map(|row| bare(row).to_owned()).collect())
    }
}

impl SentDeck {
    /// The row a host complained about ([`Refusal::DeckCard`]). `None`: there is
    /// no such row, whatever the host says.
    #[must_use]
    pub fn row(&self, number: u16) -> Option<&str> {
        let all = [&self.cards, &self.sideboard, &self.commanders];
        let mut rows = all.into_iter().flatten();
        rows.nth(number.into()).map(String::as_str)
    }

    /// Whether the host takes a deck of this size
    /// ([`baylee_core::decklimits`]). Asked by the guest before sending and by
    /// the host before anything reads it.
    ///
    /// # Errors
    /// The first limit it breaks.
    pub fn measured(&self) -> Result<(), Oversize> {
        decklimits::whole(
            &self.name,
            &self.format,
            &self.cards,
            &self.sideboard,
            &self.commanders,
        )
    }
}

/// What the party says to a guest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Tell {
    /// The request with this number is done; the change follows as a
    /// [`Tell::Party`], or came before.
    Done {
        /// The request's number.
        id: u32,
    },
    /// The request with this number changed nothing.
    Refused {
        /// The request's number.
        id: u32,
        /// Why.
        why: Refusal,
    },
    /// The party as it is now.
    Party(Box<PartyView>),
    /// The last message: the connection closes, and the pass is void.
    Bye(Bye),
}

/// Why the host closed the party to somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bye {
    /// The host ended the party.
    Ended,
    /// The host removed this person.
    Removed,
}

/// Why a request changed nothing. A client has its own words for each, in the
/// player's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// The table is gone.
    NoTable,
    /// The table has no such chair.
    NoChair,
    /// Somebody sits there, or the chair is the house's.
    Taken,
    /// One has no chair at this table, or has one already.
    NotSeated,
    /// The game has begun, or is not over.
    NotNow,
    /// The places changed since; look again.
    Changed,
    /// Pick a deck first.
    NoDeck,
    /// The deck is too large ([`baylee_core::decklimits`]), or a row is none.
    DeckSize,
    /// This build has no card for the row with this number: main deck first,
    /// then the sideboard, then the commanders.
    DeckCard(u16),
    /// The deck cannot be played as it is: a printing or a commander that
    /// does not fit.
    DeckShape,
    /// The deck before this one is still being read: one at a time.
    Checking,
    /// Somebody is not ready, or a chair is empty or has no deck.
    NotReady,
    /// The table's settings do not go together.
    Setup,
    /// The name is none, or another team has it.
    Name,
    /// There is no room for another.
    Full,
    /// The table's engine did not answer.
    Engine,
    /// The host cannot play the requested game type.
    GameType,
}

/// The party as one person sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartyView {
    /// Its id.
    pub party: Uuid,
    /// What it is called.
    pub name: String,
    /// Who is reading, by [`Person::id`].
    pub you: u32,
    /// Whose computer it runs on.
    pub host: u32,
    /// Whether anybody new can come in.
    pub locked: bool,
    /// Everybody who was let in and not removed, the host first.
    pub people: Vec<Person>,
    /// The tables, oldest first.
    pub tables: Vec<TableView>,
}

/// Somebody at the party.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    /// Theirs for this party.
    pub id: u32,
    /// Theirs alone: two who typed the same get a number.
    pub name: String,
    /// Whether they are connected.
    pub here: bool,
}

/// How far a table is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableState {
    /// People sit down and pick decks.
    Gathering,
    /// The engine deals. Lasts a moment.
    Starting,
    /// Being played: a seated person connects to
    /// [`Place::Seat`](crate::opening::Place::Seat).
    Playing,
    /// The game ended. The chairs stay until the host opens the table again.
    Over,
    /// The table's engine stopped before the game ended.
    Broken,
}

/// One table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableView {
    /// Only seated players receive the host's list in a Same deck room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_deck: Option<baylee_core::deckrow::SharedDeck>,
    /// Its id, and its game's: another one for each game.
    pub id: Uuid,
    /// What people call it: the lowest free number from one when it was opened, and
    /// the same until it is closed.
    pub number: u8,
    /// How far it is.
    pub state: TableState,
    /// The chairs in seat order.
    pub chairs: Vec<ChairView>,
    /// Shared rules and starting positions.
    pub setup: RoomSetup,
    /// The arrangement [`Ask::Places`] is asked against, with the requests that
    /// concern the reader.
    pub places: SeatLayout,
    /// What the teams are called.
    pub team_names: TeamNames,
    /// Whether the host could begin now.
    pub startable: bool,
}

/// One chair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChairView {
    /// Who.
    pub sitter: Sitter,
    /// With what.
    pub deck: DeckState,
    /// Whether they are ready. The house always is.
    pub ready: bool,
    /// The team, from one; `None` for a chair on its own.
    pub team: Option<u8>,
    /// Whether the house plays this chair to the end of a running game for
    /// somebody who left it, was removed, or was given up on. Nobody connects
    /// to it any more.
    pub stand_in: bool,
}

/// Who sits in a chair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sitter {
    /// Nobody yet: a person can sit down.
    Nobody,
    /// Somebody at the party.
    Person(u32),
    /// The house, at this level (`AIProfile::NAMED`).
    House(String),
}

/// What is known about a chair's deck.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum DeckState {
    /// None picked.
    None,
    /// One is being read.
    Checking,
    /// This one. Its cards are nobody's business before the game.
    Chosen {
        /// Its name.
        name: String,
        /// Its format; empty for none.
        format: String,
        /// How many cards the main deck has.
        cards: u32,
        /// What breaks the table's format. Advice: nothing is refused for it.
        warning: Option<DeckWarning>,
    },
}

impl Request {
    /// Reads a guest's text frame.
    ///
    /// # Errors
    /// [`Broken`] past the limit or for anything that is no request. The host
    /// hangs up: our own client sends none.
    pub fn read(frame: &str) -> Result<Self, Broken> {
        if frame.len() > ASK_BYTES {
            return Err(Broken);
        }
        serde_json::from_str(frame).map_err(|_| Broken)
    }

    /// The text frame to send.
    #[must_use]
    pub fn write(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

impl Tell {
    /// Reads the host's text frame, with every word in it cleaned for one's own
    /// screen.
    ///
    /// # Errors
    /// [`Broken`] past the limits or for anything else.
    pub fn read(frame: &str) -> Result<Self, Broken> {
        if frame.len() > TELL_BYTES {
            return Err(Broken);
        }
        let mut tell: Self = serde_json::from_str(frame).map_err(|_| Broken)?;
        if let Self::Party(party) = &mut tell {
            party.tidy()?;
        }
        Ok(tell)
    }

    /// The text frame to send.
    #[must_use]
    pub fn write(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

impl PartyView {
    /// Somebody at the party by number.
    #[must_use]
    pub fn person(&self, id: u32) -> Option<&Person> {
        self.people.iter().find(|person| person.id == id)
    }

    fn tidy(&mut self) -> Result<(), Broken> {
        if self.people.len() > PEOPLE || self.tables.len() > TABLES {
            return Err(Broken);
        }
        self.name = text::line(&self.name, text::PARTY);
        for person in &mut self.people {
            person.name = text::person(&person.name);
        }
        self.tables.iter_mut().try_for_each(TableView::tidy)
    }
}

impl TableView {
    /// The reader's chair, if they have one here.
    #[must_use]
    pub fn chair_of(&self, person: u32) -> Option<u8> {
        self.chairs
            .iter()
            .position(|chair| chair.sitter == Sitter::Person(person))
            .and_then(|at| u8::try_from(at).ok())
    }

    fn tidy(&mut self) -> Result<(), Broken> {
        let chairs = self.chairs.len();
        if !(2..=CHAIRS).contains(&chairs)
            || self.places.offers.len() > CHAIRS
            || self.setup.validate(chairs).is_err()
        {
            return Err(Broken);
        }
        for seat in &mut self.setup.seats {
            for card in &mut seat.permanents {
                *card = text::line(card, 500);
            }
            for counter in seat.counters.iter_mut().flatten() {
                counter.kind = text::line(&counter.kind, 40);
            }
        }
        for chair in &mut self.chairs {
            if let Sitter::House(level) = &mut chair.sitter {
                *level = text::line(level, LEVEL);
            }
            if let DeckState::Chosen {
                name,
                format,
                warning,
                ..
            } = &mut chair.deck
            {
                *name = text::deck(name);
                *format = text::line(format, decklimits::MAX_FORMAT_BYTES);
                if let Some(warning) = warning {
                    warning.format = text::line(&warning.format, decklimits::MAX_FORMAT_BYTES);
                    warning.problems.truncate(MAX_PROBLEMS);
                    warning.hidden.truncate(MAX_PROBLEMS);
                }
            }
        }
        Ok(())
    }
}
