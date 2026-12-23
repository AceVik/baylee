//! What an offline room holds decks to: the formats its host admits, whether
//! their bans hold, and whether a deck that breaks them may still play. The
//! bans are the ones compiled in; a list of one's own lives on a gateway.

use super::{Offline, Room, StoredDeck};
use baylee_cards::formats::{DeckSize, admitted};
use baylee_cardtext::{BansFrom, FormatPick, MAX_ADMITTED_FORMATS, RulesPick};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::LobbyEvent;

impl Room {
    /// The formats the host named, by key.
    pub(super) fn admitted_keys(&self) -> Vec<String> {
        let formats = self.rules.formats.iter();
        formats.map(|one| one.format.clone()).collect()
    }

    /// The admitted format this deck is held to, where the host named any.
    pub(super) fn admitted(&self, deck: &StoredDeck, declared: &str) -> Option<&FormatPick> {
        let count = |rows: &[String]| -> usize {
            rows.iter()
                .filter_map(|row| baylee_core::deckrow::parse(row).ok())
                .map(|row| row.count as usize)
                .sum()
        };
        let size = DeckSize {
            main: count(&deck.cards),
            side: count(&deck.sideboard),
            leaders: deck.commanders.len(),
        };
        let formats = self.rules.formats.iter().map(|one| one.format.as_str());
        self.rules.formats.get(admitted(formats, declared, size)?)
    }
}

impl Offline {
    /// The host's choice. Whoever was ready says so again.
    pub(super) fn rule(&mut self, rules: RulesPick, lang: Lang) -> LobbyEvent {
        let listed = |bans: BansFrom| bans == BansFrom::List;
        if listed(rules.bans)
            || rules.formats.iter().any(|one| one.bans.is_some_and(listed))
            || rules.formats.len() > MAX_ADMITTED_FORMATS
        {
            return LobbyEvent::Failed(Phrase::ListNeedsGateway.text(lang).to_string());
        }
        let Some(room) = self.room.as_mut().filter(|room| !room.playing) else {
            return LobbyEvent::Failed("no table is open".to_string());
        };
        if room.rules != rules {
            room.rules = rules;
            for chair in &mut room.chairs {
                chair.ready &= chair.kind == baylee_client_core::lobby::SeatKind::Ai;
            }
        }
        LobbyEvent::Moved
    }

    /// The first chair whose deck a room that must be kept to turns away.
    pub(super) fn turned_away(&self, room: &Room) -> Option<usize> {
        if !room.rules.strict {
            return None;
        }
        room.chairs.iter().enumerate().position(|(at, chair)| {
            self.deck_warning(room, at, chair)
                .is_some_and(|warning| !warning.problems.is_empty())
        })
    }
}

#[cfg(test)]
mod tests;
