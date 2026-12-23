//! What a host asks to open.

use serde::{Deserialize, Serialize};

/// What a host wants to open. Never sent to another seat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DraftSource {
    /// Fifteen distinct supported cards per pack, with colour balancing.
    Baylee {
        /// A set code to use its printed rarities, or the whole registry.
        set: Option<String>,
    },
    /// Historical eight-card boosters with complete weighted sheets.
    Edition {
        /// One of the codes in [`DraftSource::EDITIONS`].
        set: String,
    },
    /// A finite pool, shuffled once and dealt without replacement.
    Cube {
        /// English card names or counted deck rows, up to 1,000 copies.
        cards: Vec<String>,
    },
    /// The boosters a set was sold in, for a set whose every card is here.
    /// A gateway up to 0.4.4 refuses this name; it also has no list of sets.
    Booster {
        /// A code from [`super::DraftSets`].
        set: String,
    },
}

impl DraftSource {
    /// Edition codes and product names for the lobby. CHAOS mixes three
    /// boosters of each edition for each chair.
    pub const EDITIONS: &'static [(&'static str, &'static str)] = &[
        ("DRK", "The Dark"),
        ("FEM", "Fallen Empires"),
        ("CHAOS", "The Dark + Fallen Empires"),
    ];
}
