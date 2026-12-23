//! What a few cards ask of the whole game: which permanents have dealt combat
//! damage, and how many extra turns a player has begun.
//!
//! Nothing is written down, and nothing hashed, in a game without such a card,
//! so every other game keeps its records and its replay hashes.

use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

/// The facts, and which of them a card of this game asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameFacts {
    asks_combat_damagers: bool,
    asks_extra_turns: bool,
    combat_damagers: BTreeSet<DamageSourceRef>,
    extra_turns_begun: BTreeMap<PlayerId, u32>,
}

impl GameFacts {
    /// Keeps from now on what `def` asks for.
    pub(crate) fn ask_for(&mut self, def: &baylee_cards_dsl::CardDef) {
        self.asks_combat_damagers |= super::reads::card_reads_combat_damagers(def);
        self.asks_extra_turns |= super::reads::card_reads_extra_turns_begun(def);
    }

    /// Facts that are all asked for.
    #[cfg(test)]
    pub(crate) fn asking_all() -> Self {
        Self {
            asks_combat_damagers: true,
            asks_extra_turns: true,
            ..Self::default()
        }
    }

    /// Notes that this permanent dealt combat damage. `true` when that is new
    /// and somebody asks, so that effects which ask are applied again.
    pub(crate) fn note_combat_damage(&mut self, source: DamageSourceRef) -> bool {
        self.asks_combat_damagers && self.combat_damagers.insert(source)
    }

    /// Whether this incarnation of a permanent has dealt combat damage
    /// (CR 400.7: one that comes back has not).
    pub(crate) fn has_dealt_combat_damage(&self, source: DamageSourceRef) -> bool {
        self.combat_damagers.contains(&source)
    }

    /// Notes that `player` begins an extra turn (CR 500.7).
    pub(crate) fn note_extra_turn(&mut self, player: PlayerId) {
        if self.asks_extra_turns {
            let turns = self.extra_turns_begun.entry(player).or_default();
            *turns = turns.saturating_add(1);
        }
    }

    /// The extra turns `player` has begun this game.
    pub(crate) fn extra_turns_begun(&self, player: PlayerId) -> u32 {
        self.extra_turns_begun.get(&player).copied().unwrap_or(0)
    }

    /// The facts for the loop check, with objects by their place.
    pub(crate) fn hash_by_place<H: Hasher>(&self, h: &mut H, position: &impl Fn(ObjectId) -> u32) {
        if !self.combat_damagers.is_empty() {
            h.write_u16(631);
            for source in &self.combat_damagers {
                h.write_u32(position(source.object));
            }
        }
        self.hash_extra_turns(h);
    }

    fn hash_extra_turns<H: Hasher>(&self, h: &mut H) {
        if !self.extra_turns_begun.is_empty() {
            h.write_u16(632);
            self.extra_turns_begun.hash(h);
        }
    }
}

impl Hash for GameFacts {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if !self.combat_damagers.is_empty() {
            h.write_u16(631);
            self.combat_damagers.hash(h);
        }
        self.hash_extra_turns(h);
    }
}
