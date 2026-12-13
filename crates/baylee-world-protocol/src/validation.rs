//! Validate the shape and rendering cost of an entire projection before any
//! part reaches the scene, audio or HUD. The authority still checks game rules.

use crate::{
    Actor, Event, Member, NPC_LIMIT, Npc, NpcRole, PARTY_LIMIT, Quest, Snapshot, Words, ZONE_LIMIT,
};
use std::collections::BTreeSet;
use uuid::Uuid;

#[cfg(test)]
mod tests;

fn text(value: &str, max: usize) -> bool {
    value.len() <= max && !value.trim().is_empty() && !value.chars().any(char::is_control)
}

impl Words {
    /// Both translations contain plain displayable text of at most `max` bytes.
    #[must_use]
    pub fn valid(&self, max: usize) -> bool {
        text(&self.de, max) && text(&self.en, max)
    }
}

impl Npc {
    /// Validate model, location, stock, text and recording key. A valid key
    /// can select an installed recording, never a path supplied by a peer.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.id != 0
            && self.at.in_bounds()
            && self.appearance.valid()
            && self.name.valid(64)
            && self.dialogue.valid(512)
            && self.voice.as_deref().is_none_or(|key| {
                !key.is_empty()
                    && key.len() <= 48
                    && key.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.')
                    })
            })
            && self.offers.len() <= 3
            && (self.role == NpcRole::Merchant) != self.offers.is_empty()
            && self.offers.iter().all(|offer| offer.price > 0)
            && distinct(self.offers.iter().map(|offer| offer.item))
    }
}

impl Quest {
    /// The content loader also checks references against its NPC registry.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.id != 0
            && self.from != 0
            && self.to != 0
            && self.title.valid(96)
            && self.description.valid(512)
    }
}

impl Actor {
    /// Public avatar data suitable for a local scene.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.id.get_version_num() == 7
            && self.at.in_bounds()
            && self.appearance.valid()
            && text(&self.name, 128)
    }
}

impl Member {
    /// Group members can be in a different zone.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.id.get_version_num() == 7 && text(&self.name, 128)
    }
}

fn distinct<T: Ord>(mut ids: impl Iterator<Item = T>) -> bool {
    let mut seen = BTreeSet::new();
    ids.all(|id| seen.insert(id))
}

impl Snapshot {
    /// Check every visible collection before committing the new projection.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.actors.len() <= ZONE_LIMIT
            && self.npcs.len() <= NPC_LIMIT
            && self.party.len() <= PARTY_LIMIT
            && self.me.valid()
            && self.exit.in_bounds()
            && self.actors.iter().all(Actor::valid)
            && self.actors.iter().any(|a| a.id == self.me.id)
            && distinct(self.actors.iter().map(|a| a.id))
            && self.npcs.iter().all(Npc::valid)
            && distinct(self.npcs.iter().map(|n| n.id))
            && self.party.iter().all(Member::valid)
            && distinct(self.party.iter().map(|m| m.id))
            && self.invitation.as_ref().is_none_or(Member::valid)
            && self.quest.as_ref().is_none_or(Quest::valid)
            && self
                .proposal
                .is_none_or(|check| check.id.get_version_num() == 7 && check.enemy != 0)
            && self.trade.is_none_or(|t| {
                t.id.get_version_num() == 7
                    && t.other != self.me.id
                    && t.give != t.receive
                    && self
                        .party
                        .iter()
                        .any(|m| m.id == t.other && m.zone == self.me.zone)
            })
    }
}

impl Event {
    /// Validate one complete decoded event. The caller must enforce the
    /// encoded size limit before deserialization and never log seat payloads.
    #[must_use]
    pub fn valid(&self) -> bool {
        match self {
            Self::Create | Self::Notice(_) => true,
            Self::Dialogue(id) => *id != 0,
            Self::View(snapshot) => snapshot.valid(),
            Self::Chat(message) => message.valid(),
            Self::Motion { actors, npcs, .. } => {
                actors.len() <= ZONE_LIMIT
                    && npcs.len() <= NPC_LIMIT
                    && actors
                        .iter()
                        .all(|p| p.id.get_version_num() == 7 && p.at.in_bounds())
                    && npcs.iter().all(|p| p.id != 0 && p.at.in_bounds())
                    && distinct(actors.iter().map(|p| p.id))
                    && distinct(npcs.iter().map(|p| p.id))
            }
            Self::Seat { game, token, seat } => {
                usize::from(*seat) < PARTY_LIMIT
                    && game.len() == 36
                    && Uuid::try_parse(game)
                        .is_ok_and(|id| id.get_version_num() == 7 && id.to_string() == *game)
                    && token.len() == 64
                    && token
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            }
        }
    }
}
