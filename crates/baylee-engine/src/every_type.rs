//! "Every creature type", "every land type" and what may be chosen as one, as
//! a game of some rules revision reads them.

use baylee_core::generated::subtypes::ALL_LAND_TYPES;
use baylee_core::ids::SubtypeId;
use baylee_core::types::SubtypeSet;

/// The rules revision that reads the lists of CR 205.3i and 205.3m.
///
/// `COMPAT(rules_revision 10)`: below it every name of the subtype catalog
/// counted, Chicken and Cloud among them.
const REVISION: u16 = 10;

/// Every creature type (CR 205.3m).
#[must_use]
pub const fn creature(rules_revision: u16) -> SubtypeSet {
    if rules_revision < REVISION {
        SubtypeSet::ALL_CREATURE
    } else {
        SubtypeSet::EVERY_CREATURE_TYPE
    }
}

/// Every land type (CR 205.3i).
#[must_use]
pub const fn land(rules_revision: u16) -> SubtypeSet {
    if rules_revision < REVISION {
        ALL_LAND_TYPES
    } else {
        SubtypeSet::EVERY_LAND_TYPE
    }
}

/// What a card's own list of types leaves to choose from.
#[must_use]
pub(crate) fn of_list(types: &[SubtypeId], rules_revision: u16) -> Vec<SubtypeId> {
    types
        .iter()
        .copied()
        .filter(|subtype| {
            rules_revision < REVISION || !SubtypeSet::OUTSIDE_THE_RULES.contains(*subtype)
        })
        .collect()
}
