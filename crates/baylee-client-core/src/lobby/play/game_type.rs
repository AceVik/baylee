//! STAND-IN for `baylee_core::preset::GameType` until the branch that has it
//! is merged: the same names and the same table, without the presets' checks.
//! With the merge this file goes and `kinds.rs` imports core's.

use baylee_core::preset::TableModes;
use std::ops::RangeInclusive;

/// The game the seats play, independent of how each deck was built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameType {
    /// Two individual players.
    Duel,
    /// Three or more individual players.
    FreeForAll,
    /// Assigned sides with individual turns and totals.
    Teams,
    /// Two pairs with shared turns and totals.
    TwoHeadedGiant,
    /// Defeat both seats across the table.
    Star,
    /// A Baron, a Traitor and the Peasants.
    Traitor,
    /// Two Emperors with two generals each.
    Emperor,
    /// One against the others, without schemes.
    Archenemy,
    /// Teams disclosed during play.
    HiddenTeams,
}

impl GameType {
    /// The numbers of seats the client may offer.
    #[must_use]
    pub const fn seat_bounds(self) -> RangeInclusive<usize> {
        match self {
            Self::Duel => 2..=2,
            Self::FreeForAll => 3..=8,
            Self::Teams | Self::HiddenTeams => 2..=8,
            Self::TwoHeadedGiant => 4..=4,
            Self::Star => 5..=5,
            Self::Traitor => 4..=8,
            Self::Emperor => 6..=6,
            Self::Archenemy => 3..=4,
        }
    }

    /// Chair assignments for a new table.
    #[must_use]
    pub fn initial_teams(self, chairs: usize) -> Option<Vec<Option<u8>>> {
        if !self.seat_bounds().contains(&chairs) {
            return None;
        }
        let mut teams = vec![None; chairs];
        if matches!(self, Self::Teams | Self::TwoHeadedGiant) {
            let (left, right) = teams.split_at_mut(chairs.div_ceil(2));
            left.fill(Some(1));
            right.fill(Some(2));
        }
        Some(teams)
    }

    /// Whether the selected modes are known and may be combined with this type.
    #[must_use]
    pub fn compatible_modes(self, modes: &TableModes) -> bool {
        let planes = !matches!(
            self,
            Self::Star | Self::Traitor | Self::Emperor | Self::Archenemy
        );
        (planes || modes.planechase.is_none()) && modes.is_valid()
    }

    /// Whether a host can admit players to this type on this build.
    #[must_use]
    pub const fn hosted(self) -> bool {
        matches!(
            self,
            Self::Duel | Self::FreeForAll | Self::Teams | Self::TwoHeadedGiant
        )
    }
}
