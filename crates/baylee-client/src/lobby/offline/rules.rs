//! What an offline room holds decks to: the formats its host admits, whether
//! their bans hold, and whether a deck that breaks them may still play. The
//! bans are the ones compiled in; a list of one's own lives on a gateway.

use super::{Offline, Room};
use baylee_cardtext::{BansFrom, MAX_ADMITTED_FORMATS, RulesPick};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::LobbyEvent;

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
        (0..room.chairs.len()).find(|at| {
            self.deck_warning(room, *at)
                .is_some_and(|warning| !warning.problems.is_empty())
        })
    }
}

#[cfg(test)]
mod tests;
