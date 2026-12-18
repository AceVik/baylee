//! Rune choices are private to a deck. None changes maximum life, so
//! switching a loadout cannot create health or lower a wounded hero's cap.

use super::{TalentEffects, Tree, effects::Bonus};
use serde::{Deserialize, Serialize};

/// Stable order for the rune list and the three-bit socket encoding.
/// The saved value is the discriminant plus one. Zero is an empty socket.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Rune {
    /// Chance of a card from the opposing deck.
    Prism = 0,
    /// Additional recovery on a win.
    Heart = 1,
    /// Combat gold.
    Fang = 2,
    /// Experience from encounters and quests.
    Star = 3,
    /// Resale premium.
    Crown = 4,
    /// Movement speed.
    Feather = 5,
    /// A universal rune for loot and surplus healing.
    Ember = 6,
}

impl Rune {
    /// Every rune in save order.
    pub const ALL: [Self; 7] = [
        Self::Prism,
        Self::Heart,
        Self::Fang,
        Self::Star,
        Self::Crown,
        Self::Feather,
        Self::Ember,
    ];

    /// A matching socket strengthens the rune. Ember has the same
    /// contribution across all six schools.
    pub const fn affinity(self) -> Option<Tree> {
        match self {
            Self::Prism => Some(Tree::Mysticism),
            Self::Heart => Some(Tree::Survival),
            Self::Fang => Some(Tree::Summoning),
            Self::Star => Some(Tree::Fate),
            Self::Crown => Some(Tree::Trade),
            Self::Feather => Some(Tree::Exploration),
            Self::Ember => None,
        }
    }

    /// Preview this rune in a particular socket before any character caps.
    pub fn effects(self, socket: Tree) -> TalentEffects {
        let mut delta = TalentEffects::default();
        self.add(socket, &mut delta);
        delta
    }

    pub(super) fn add(self, socket: Tree, delta: &mut TalentEffects) {
        let resonance = self.affinity() == Some(socket);
        let bonus = match self {
            Self::Prism => Bonus::Cards(if resonance { 5 } else { 3 }),
            Self::Heart => Bonus::RecoveryTenths(if resonance { 4 } else { 2 }),
            Self::Fang => Bonus::Gold(if resonance { 7 } else { 4 }),
            Self::Star => Bonus::Experience(if resonance { 7 } else { 4 }),
            Self::Crown => Bonus::Sale(if resonance { 5 } else { 3 }),
            Self::Feather => Bonus::Speed(if resonance { 3 } else { 2 }),
            Self::Ember => {
                Bonus::Loot(3).add(delta, 1);
                Bonus::Healing(3)
            }
        };
        bonus.add(delta, 1);
    }
}
