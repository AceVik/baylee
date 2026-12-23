//! Several decks for one chair of the local table, as a gateway has them
//! (`docs/protocol.md` §"Several decks for an AI's chair"): this process
//! starts the game, so this process draws.

use super::{Chair, LobbyEvent, Offline, Room, StoredDeck};
use baylee_cardtext::DeckWarning;
use baylee_client_core::lobby::{ChairDecks, ListedDeck, TableDecks};
use baylee_protocol::decksets;

/// An even index below `count`, from the platform's randomness and never
/// from a game's seed.
pub(in crate::lobby) fn even_index(count: usize) -> usize {
    decksets::even_index(count, || {
        let mut bytes = [0u8; 8];
        match getrandom::fill(&mut bytes) {
            Ok(()) => u64::from_le_bytes(bytes),
            // No randomness at all: the first deck, rather than no game.
            Err(_) => 0,
        }
    })
}

impl Chair {
    /// The deck this chair plays in the game about to start: one of its set.
    pub(super) fn draw(&self) -> Option<String> {
        self.set.get(even_index(self.set.len())).cloned()
    }

    /// The chair plays exactly this deck.
    pub(super) fn fix(&mut self, deck: String) {
        self.set.clear();
        self.deck = Some(deck);
        self.deck_locked = true;
    }
}

impl Offline {
    /// What a chair brings when nobody chose: round-robin over what there
    /// is, so a four-seat table with two decks is two mirrors rather than
    /// four of one.
    pub(super) fn own_deck(&self, at: usize) -> Option<String> {
        self.decks
            .get(at % self.decks.len().max(1))
            .map(|deck| deck.id.clone())
    }

    /// Every deck a chair may play as things stand: the one an agent brought,
    /// the one fixed or drawn, else all of its set.
    pub(super) fn possible_decks<'a>(
        &'a self,
        room: &'a Room,
        at: usize,
        chair: &'a Chair,
    ) -> Vec<&'a StoredDeck> {
        if let Some(deck) = room.mcp_decks.get(&at) {
            return vec![deck];
        }
        chair
            .deck
            .iter()
            .chain(chair.set.iter().filter(|_| chair.deck.is_none()))
            .filter_map(|id| self.deck(id))
            .collect()
    }

    /// The decks the table is told of: the set even once one of it is drawn,
    /// as a gateway's listing has it.
    fn told_decks<'a>(
        &'a self,
        room: &'a Room,
        at: usize,
        chair: &'a Chair,
    ) -> Vec<&'a StoredDeck> {
        if chair.set.is_empty() || room.mcp_decks.contains_key(&at) {
            return self.possible_decks(room, at, chair);
        }
        chair.set.iter().filter_map(|id| self.deck(id)).collect()
    }

    /// The chair's deck, or its set as one line.
    pub(super) fn deck_line(&self, room: &Room, at: usize, chair: &Chair) -> String {
        let names: Vec<&str> = self
            .told_decks(room, at, chair)
            .into_iter()
            .map(|deck| deck.name.as_str())
            .collect();
        decksets::line(names.into_iter())
    }

    /// The format of the chair's deck; a set's where all of it shares one.
    pub(super) fn deck_format(&self, room: &Room, at: usize, chair: &Chair) -> String {
        let mut formats = self
            .told_decks(room, at, chair)
            .into_iter()
            .map(StoredDeck::format);
        let Some(first) = formats.next() else {
            return String::new();
        };
        if formats.all(|format| format == first) {
            first
        } else {
            baylee_cards::formats::FREEFORM.to_owned()
        }
    }

    /// What the chair's deck is warned of; for a set, what any of it is, as
    /// far as it is held to one format.
    pub(super) fn deck_warning(
        &self,
        room: &Room,
        at: usize,
        chair: &Chair,
    ) -> Option<DeckWarning> {
        let mut whole: Option<DeckWarning> = None;
        for deck in self.possible_decks(room, at, chair) {
            let Some(one) = self.warning_of(room, at, deck) else {
                continue;
            };
            match &mut whole {
                None => whole = Some(one),
                Some(warning) if warning.format == one.format => {
                    warning.unchecked |= one.unchecked;
                    warning.catalog_missing |= one.catalog_missing;
                    for problem in one.problems {
                        if !warning.problems.contains(&problem) {
                            warning.problems.push(problem);
                        }
                    }
                }
                Some(_) => {}
            }
        }
        whole
    }

    /// Gives a chair the decks it draws from, as the gateway's route does.
    pub(super) fn set_chair_decks(&mut self, seat: u32, decks: Vec<String>) -> LobbyEvent {
        let refused = |why: &str| LobbyEvent::Failed(why.to_string());
        let at = seat as usize;
        if decks.len() > decksets::MAX {
            return refused("too many decks for one chair");
        }
        if decks.iter().any(|id| self.deck(id).is_none()) {
            return refused("no such deck");
        }
        if (1..decks.len()).any(|i| decks[..i].contains(&decks[i])) {
            return refused("a deck is named twice");
        }
        let own = self.own_deck(at);
        let Some(room) = self.room.as_mut() else {
            return refused("no table is open");
        };
        if room.playing {
            return refused("game already started");
        }
        if at == room.keyboard {
            return refused("someone is sitting there");
        }
        let Some(chair) = room.chairs.get_mut(at) else {
            return refused("no such chair");
        };
        chair.set.clear();
        chair.deck_locked = !decks.is_empty();
        chair.deck = match decks.len() {
            0 => own,
            1 => decks.into_iter().next(),
            _ => {
                chair.set = decks;
                None
            }
        };
        room.mcp_decks.remove(&at);
        room.chairs[room.keyboard].ready = false;
        room.places.changed();
        LobbyEvent::Moved
    }

    /// Which decks the host gave the chairs no person plays.
    pub(super) fn table_decks(&self) -> TableDecks {
        let chairs = self.room.iter().flat_map(|room| {
            room.chairs
                .iter()
                .enumerate()
                .filter(|(at, chair)| {
                    *at != room.keyboard && chair.deck_locked && !room.mcp_decks.contains_key(at)
                })
                .map(|(at, chair)| ChairDecks {
                    decks: chair
                        .deck
                        .iter()
                        .filter(|_| chair.set.is_empty())
                        .chain(&chair.set)
                        .filter_map(|id| self.deck(id))
                        .map(|deck| ListedDeck {
                            deck_id: Some(deck.id.clone()),
                            format: deck.format(),
                            name: deck.name.clone(),
                        })
                        .collect(),
                    seat: u32::try_from(at).unwrap_or(u32::MAX),
                })
        });
        TableDecks {
            chairs: chairs.collect(),
            max: decksets::MAX,
            // The decks every install brings are among the player's own
            // here, whose rows say how they stand.
            illegal: Vec::new(),
        }
    }

    /// Takes a deleted deck out of every chair that was bringing it. One
    /// deck left of a set is that deck.
    pub(super) fn forget_deck(&mut self, id: &str) {
        for chair in self.room.iter_mut().flat_map(|room| &mut room.chairs) {
            if chair.deck.as_deref() == Some(id) {
                chair.deck = None;
                chair.deck_locked = false;
                chair.ready = false;
            }
            chair.set.retain(|deck| deck != id);
            if let [last] = &chair.set[..] {
                let last = last.clone();
                chair.fix(last);
            }
        }
    }
}

#[cfg(test)]
impl Offline {
    /// A local table's performer with these decks of the player's beside the
    /// built-in ones: id, name, the one land each is made of, and who
    /// commands it (nobody: freeform).
    pub(in crate::lobby) fn holding(decks: &[(&str, &str, &str, &str)]) -> Self {
        let mut offline = Self::without_a_file();
        for (id, name, land, commander) in decks {
            let led = !commander.is_empty();
            offline.decks.push(StoredDeck {
                id: (*id).into(),
                name: (*name).into(),
                cards: vec![format!("{} {land}", if led { 99 } else { 60 })],
                commanders: led.then(|| (*commander).to_owned()).into_iter().collect(),
                format: Some(if led { "commander" } else { "freeform" }.into()),
                ..StoredDeck::default()
            });
        }
        offline
    }
}

#[cfg(test)]
mod tests;
