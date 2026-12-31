//! The decks an AI's chair draws one of at the start
//! (`docs/protocol/chairs.md` §"Several decks for an AI's chair"): what
//! the table may read of them, and what the host sends.
//!
//! The listing shows a set as one line of names. Which decks those are is a
//! question of its own, asked once the line changes, and a gateway that does
//! not know the question answers it with [`Reading::Unsupported`]: this client
//! then sends one deck, and asks again with the next change and in the next
//! room, because an empty `404` can also be a proxy's in front of a newer one.

use super::{DeckLegality, GameSeat, GameSummary, Lobby, LobbyEvent, LobbyRequest, SeatKind};
use crate::i18n::Phrase;
use serde::{Deserialize, Serialize};

/// The most decks one chair takes where the gateway has not said.
pub const MAX_SET: usize = 12;

/// `GET /lobby/games/{id}/decks`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct TableDecks {
    /// The chairs the host gave decks.
    #[serde(default)]
    pub chairs: Vec<ChairDecks>,
    /// How many decks one chair may have.
    #[serde(default)]
    pub max: usize,
    /// The shared shelf's decks that break their own format's rules now: the
    /// shelf's rows do not say. For the host, who chooses.
    #[serde(default)]
    pub illegal: Vec<ShelfVerdict>,
}

/// What the server has against one deck of its shelf.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ShelfVerdict {
    /// The deck's id.
    pub deck_id: String,
    /// How it stands, as a row of `GET /decks` says it.
    pub legality: DeckLegality,
}

/// One chair and the decks it draws from; one deck is a fixed one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChairDecks {
    /// In the host's order.
    pub decks: Vec<ListedDeck>,
    /// The chair, counted from 0.
    pub seat: u32,
}

/// One deck of a chair, as the table may read it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ListedDeck {
    /// Its id, for a reader who may open the deck.
    #[serde(default)]
    pub deck_id: Option<String>,
    /// What it plays.
    #[serde(default, deserialize_with = "super::format_key")]
    pub format: String,
    /// Its name.
    pub name: String,
}

/// What asking for a table's decks came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The table's decks.
    Table(TableDecks),
    /// This gateway has no such question: it knows one deck a chair.
    Unsupported,
    /// No answer this time. The next change of the table asks again.
    Unread,
}

/// Whether this gateway takes several decks for a chair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Support {
    /// Not asked yet.
    #[default]
    Unknown,
    /// It does.
    Yes,
    /// It does not.
    No,
}

/// What was last asked of the table and what came of it.
#[derive(Clone, Debug, Default)]
pub(super) struct Sets {
    /// The room and its automated chairs' lines as they were when asked.
    asked: Option<Print>,
    /// The room the answer is about, and the answer.
    table: Option<(String, TableDecks)>,
    support: Support,
    /// A chair's decks are on their way; whether nobody pressed for them.
    watched: Option<bool>,
    /// How the last ones on their way ended, until it is read.
    ended: Option<bool>,
}

/// A room and the deck line of each of its automated chairs.
type Print = (String, Vec<(u32, String)>);

impl GameSeat {
    /// Whether no person plays this chair: the house's, a seat bridge's, a
    /// hosted model's, or an open one that is still to be given away.
    #[must_use]
    pub fn unmanned(&self) -> bool {
        !self.you
            && (self.kind == SeatKind::Ai
                || !self.taken
                || self.delegated_by.is_some()
                || self
                    .hosted
                    .as_ref()
                    .is_some_and(super::hosted::HostedChair::standing))
    }
}

fn print(game: &GameSummary) -> Print {
    (
        game.id.clone(),
        game.seats
            .iter()
            .filter(|seat| seat.unmanned())
            .map(|seat| (seat.seat, seat.deck.clone()))
            .collect(),
    )
}

impl Lobby {
    /// Whether this gateway takes several decks for a chair.
    #[must_use]
    pub const fn several_decks(&self) -> Support {
        self.sets.support
    }

    /// How many decks one chair may have here.
    #[must_use]
    pub fn most_decks(&self) -> usize {
        self.sets
            .table
            .as_ref()
            .map(|(_, table)| table.max)
            .filter(|&max| max > 0)
            .unwrap_or(MAX_SET)
    }

    /// The decks the host gave a chair, as last read; empty for a chair that
    /// plays what it plays by itself, and until they are read.
    #[must_use]
    pub fn chair_decks(&self, game_id: &str, seat: u32) -> &[ListedDeck] {
        self.sets
            .table
            .as_ref()
            .filter(|(id, _)| id == game_id)
            .and_then(|(_, table)| table.chairs.iter().find(|chair| chair.seat == seat))
            .map_or(&[], |chair| &chair.decks)
    }

    /// Asks which decks the room's automated chairs draw from, when what the
    /// list says of them has changed since it was last asked.
    pub fn read_chair_decks(&mut self) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        let print = self.print_of_the_room()?;
        if print.1.is_empty() || self.sets.asked.as_ref() == Some(&print) {
            return None;
        }
        let game_id = print.0.clone();
        self.sets.asked = Some(print);
        self.busy = true;
        self.refreshing = true;
        Some(LobbyRequest::LoadChairDecks { game_id })
    }

    /// The room this player waits in as the list has it now.
    fn print_of_the_room(&self) -> Option<Print> {
        let waiting = self.awaiting()?;
        let game = self
            .games()
            .iter()
            .find(|game| game.id == waiting.game_id && game.state == "waiting")?;
        Some(print(game))
    }

    /// Gives a chair without a person the decks it draws from: one is a
    /// fixed deck, none is back to what the chair plays by itself. The ids
    /// are this account's own decks' and the shared shelf's.
    pub fn set_chair_decks(
        &mut self,
        game_id: &str,
        seat: u32,
        decks: Vec<String>,
    ) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        // Two decks of one name read alike in the list.
        self.sets.asked = None;
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::SetChairDecks {
            game_id: game_id.to_string(),
            seat,
            decks,
        })
    }

    /// What the server has against this deck of its shelf, if anything.
    #[must_use]
    pub fn shelf_deck_illegal(&self, id: &str) -> Option<&DeckLegality> {
        let (_, table) = self.sets.table.as_ref()?;
        let verdict = table.illegal.iter().find(|one| one.deck_id == id)?;
        Some(&verdict.legality)
    }

    /// Watches the request just made for a chair's decks until it is
    /// answered ([`Self::choice_ended`]). A quiet one was nobody's press:
    /// refused, it says nothing and opens nothing.
    pub fn watch_choice(&mut self, quiet: bool) {
        self.sets.watched = Some(quiet);
        self.sets.ended = None;
    }

    /// Whether the table took the decks last watched; told once.
    pub fn choice_ended(&mut self) -> Option<bool> {
        self.sets.ended.take()
    }

    /// Notes what became of the decks on their way, and swallows the refusal
    /// of a quiet one.
    pub(super) fn choice_answered(&mut self, event: LobbyEvent) -> Option<LobbyEvent> {
        let taken = match event {
            LobbyEvent::Moved => true,
            LobbyEvent::Failed(_)
            | LobbyEvent::DeckRefused(_)
            | LobbyEvent::GatewayLost
            | LobbyEvent::ChairDecks(Reading::Unsupported) => false,
            // The feed talks between a request and its answer.
            _ => return Some(event),
        };
        let Some(quiet) = self.sets.watched.take() else {
            return Some(event);
        };
        self.sets.ended = Some(taken);
        if quiet && matches!(event, LobbyEvent::Failed(_) | LobbyEvent::DeckRefused(_)) {
            self.clear_status();
            return None;
        }
        Some(event)
    }

    pub(super) fn chair_decks_read(&mut self, reading: Reading) {
        let asked = self.sets.asked.as_ref().map(|(id, _)| id.clone());
        self.sets.table = match reading {
            Reading::Table(table) => {
                self.sets.support = Support::Yes;
                asked.map(|id| (id, table))
            }
            Reading::Unsupported => {
                self.sets.support = Support::No;
                // Sent decks are read again; there is nothing to read here
                // before the room changes.
                if self.sets.asked.is_none() {
                    self.sets.asked = self.print_of_the_room();
                }
                None
            }
            Reading::Unread => None,
        };
    }

    /// The table was left: the next may have its id (every local one has).
    pub fn leave_chair_decks(&mut self) {
        self.sets.asked = None;
        self.sets.table = None;
        self.sets.watched = None;
        self.sets.ended = None;
        if self.sets.support == Support::No {
            self.sets.support = Support::Unknown;
        }
    }

    /// Another session: another gateway may answer it.
    pub(super) fn forget_chair_decks(&mut self) {
        self.sets = Sets::default();
    }
}
