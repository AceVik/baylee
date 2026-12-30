//! One chair, and moving between chairs.

use super::{Asker, Effect, Table};
use baylee_cardtext::DeckWarning;
use baylee_party_wire::room::{ChairView, DeckState, Refusal, SentDeck, Sitter, TableState};
use baylee_party_wire::table::Player;
use baylee_protocol::seating::{Occupant, Outcome, SeatCommand, Seating};

/// A deck the engine is reading.
#[derive(Clone, Debug)]
pub(super) struct Waits {
    pub deck: u32,
    pub sent: SentDeck,
    pub asker: Option<Asker>,
}

/// A deck the engine has read. The rows stay here as well: a table that is
/// played again has another engine.
#[derive(Clone, Debug)]
struct Held {
    deck: u32,
    sent: SentDeck,
    cards: u32,
    warning: Option<DeckWarning>,
}

#[derive(Clone, Debug)]
pub(super) struct Chair {
    sitter: Sitter,
    held: Option<Held>,
    pub waits: Option<Waits>,
    pub ready: bool,
    pub team: Option<u8>,
    pub stand_in: bool,
}

impl Default for Chair {
    fn default() -> Self {
        Self {
            sitter: Sitter::Nobody,
            held: None,
            waits: None,
            ready: false,
            team: None,
            stand_in: false,
        }
    }
}

impl Chair {
    /// Nobody's chair, on this team.
    pub fn empty(team: Option<u8>) -> Self {
        Self {
            team,
            ..Self::default()
        }
    }

    pub fn is(&self, person: u32) -> bool {
        self.sitter == Sitter::Person(person)
    }

    pub fn is_free(&self) -> bool {
        self.sitter == Sitter::Nobody
    }

    pub fn is_house(&self) -> bool {
        matches!(self.sitter, Sitter::House(_))
    }

    pub fn is_person(&self) -> bool {
        matches!(self.sitter, Sitter::Person(_))
    }

    pub fn seat(&mut self, person: u32) {
        self.sitter = Sitter::Person(person);
    }

    /// Whether that was a change.
    pub fn house(&mut self, level: String) -> bool {
        let house = Sitter::House(level);
        let changed = self.sitter != house;
        self.sitter = house;
        changed
    }

    pub fn has_deck(&self) -> bool {
        self.held.is_some() && self.waits.is_none()
    }

    pub fn shared_list(&self) -> Option<baylee_core::deckrow::SharedDeck> {
        let sent = &self.held.as_ref()?.sent;
        Some(baylee_core::deckrow::SharedDeck::from_rows(
            &sent.cards,
            &sent.sideboard,
            &sent.commanders,
        ))
    }

    pub fn deck_number(&self) -> Option<u32> {
        self.held.as_ref().map(|held| held.deck)
    }

    pub fn waits_for(&self, deck: u32) -> bool {
        self.waits.as_ref().is_some_and(|waits| waits.deck == deck)
    }

    /// Whether a game could begin as far as this chair goes.
    pub fn settled(&self) -> bool {
        !self.is_free() && self.has_deck() && (self.ready || self.is_house())
    }

    /// The deck it waited for is read. What it had before, and who asked.
    pub fn read(&mut self, cards: u32) -> (Option<u32>, Option<Asker>) {
        let Some(waits) = self.waits.take() else {
            return (None, None);
        };
        let before = self.held.replace(Held {
            deck: waits.deck,
            sent: waits.sent,
            cards,
            warning: None,
        });
        (before.map(|held| held.deck), waits.asker)
    }

    pub fn warn(&mut self, warning: Option<DeckWarning>) {
        if let Some(held) = &mut self.held {
            held.warning = warning;
        }
    }

    /// The engine is gone: nothing is being read any more. The rows are kept
    /// for the next one.
    pub fn interrupted(&mut self) -> Option<Asker> {
        self.ready = false;
        self.waits.take().and_then(|waits| waits.asker)
    }

    /// Its deck's rows, to be read again by another engine.
    pub fn take_deck(&mut self) -> Option<SentDeck> {
        self.held.take().map(|held| held.sent)
    }

    /// Every deck the engine keeps for it, and who still waits for one.
    pub fn into_decks(self) -> (impl Iterator<Item = u32>, Option<Asker>) {
        let (waiting, asker) = self
            .waits
            .map_or((None, None), |waits| (Some(waits.deck), waits.asker));
        (
            self.held.map(|held| held.deck).into_iter().chain(waiting),
            asker,
        )
    }

    /// Who plays it, by the name people know them by.
    pub fn player(&self, name: impl Fn(u32) -> String) -> Option<Player> {
        match &self.sitter {
            Sitter::Nobody => None,
            Sitter::Person(person) => Some(Player::Person(name(*person))),
            Sitter::House(level) => Some(Player::House(level.clone())),
        }
    }

    pub fn view(&self) -> ChairView {
        ChairView {
            sitter: self.sitter.clone(),
            deck: match (&self.waits, &self.held) {
                (Some(_), _) => DeckState::Checking,
                (None, None) => DeckState::None,
                (None, Some(held)) => DeckState::Chosen {
                    name: held.sent.name.clone(),
                    format: held.sent.format.clone(),
                    cards: held.cards,
                    warning: held.warning.clone(),
                },
            },
            ready: self.ready || self.is_house(),
            team: self.team,
            stand_in: self.stand_in,
        }
    }

    fn occupant(&self) -> Occupant {
        match self.sitter {
            Sitter::Nobody => Occupant::Open,
            Sitter::Person(_) => Occupant::Player,
            Sitter::House(_) => Occupant::House,
        }
    }
}

impl Table {
    /// Changes places by the shared rules. `host` is what the caller knows, not
    /// what the command says.
    pub(super) fn change_places(
        &mut self,
        person: u32,
        host: bool,
        command: SeatCommand,
        lead: u32,
        out: &mut Vec<Effect>,
    ) -> Result<(), Refusal> {
        if self.state != TableState::Gathering {
            return Err(Refusal::NotNow);
        }
        let actor = self.chair_of(person).ok_or(Refusal::NotSeated)?;
        let chairs: Vec<Occupant> = self.chairs.iter().map(Chair::occupant).collect();
        let outcome = self
            .places
            .apply(
                Seating {
                    actor,
                    host,
                    chairs: &chairs,
                },
                command,
                &mut self.setup.seats,
            )
            .ok_or(Refusal::Changed)?;
        if outcome == Outcome::Exchange {
            // The team belongs to the place, everything else to who sits there.
            let (a, b) = (usize::from(command.from), usize::from(command.to));
            let teams = (self.chairs[a].team, self.chairs[b].team);
            self.chairs.swap(a, b);
            self.chairs[a].team = teams.0;
            self.chairs[b].team = teams.1;
        }
        if outcome != Outcome::Layout {
            self.nobody_is_ready();
            self.judge(lead, out);
        }
        Ok(())
    }
}
