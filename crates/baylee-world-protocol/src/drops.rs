//! Private, one-use ground rewards. A client submits just the ID. The
//! coordinator resolves the location and prize from the saved character.

use crate::{Item, Point, Zone, decks};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Bound both the character snapshot and the number of scene objects.
pub const DROP_LIMIT: usize = 24;

/// What a successful pickup adds to the hero's possessions.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Prize {
    /// Wearable equipment or a material for the bag.
    Gear(Item),
    /// One copy indexed by the persistent Adventure catalogue.
    Card(u16),
}

/// Owned by one character, including while that player is offline.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundDrop {
    /// Opaque identifier consumed on successful pickup.
    pub id: Uuid,
    /// Area in which the encounter was won.
    pub zone: Zone,
    /// Walkable pickup point in decimetres.
    pub at: Point,
    /// Known before the player chooses to collect it.
    pub prize: Prize,
}

pub(crate) fn valid_drops(drops: &[GroundDrop]) -> bool {
    drops.len() <= DROP_LIMIT
        && drops.iter().enumerate().all(|(i, drop)| {
            drop.id.get_version_num() == 7
                && drop.at.within(drop.zone.radius())
                && !drops[..i].iter().any(|old| old.id == drop.id)
                && match drop.prize {
                    Prize::Gear(item) => item.card().is_none(),
                    Prize::Card(index) => usize::from(index) < decks::CARDS.len(),
                }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_or_ambiguous_pickups_never_enter_a_snapshot() {
        let drop = GroundDrop {
            id: Uuid::now_v7(),
            zone: Zone::Forest,
            at: Point::default(),
            prize: Prize::Card(0),
        };
        assert!(valid_drops(&[drop]));
        assert!(!valid_drops(&[drop, drop]));
        assert!(!valid_drops(&[GroundDrop {
            id: Uuid::nil(),
            ..drop
        }]));
        assert!(!valid_drops(&[GroundDrop {
            at: Point {
                x: Point::LIMIT + 1,
                z: 0
            },
            ..drop
        }]));
        assert!(!valid_drops(&[GroundDrop {
            prize: Prize::Card(u16::MAX),
            ..drop
        }]));
        let pile: Vec<_> = (0..=DROP_LIMIT)
            .map(|_| GroundDrop {
                id: Uuid::now_v7(),
                ..drop
            })
            .collect();
        assert!(valid_drops(&pile[..DROP_LIMIT]));
        assert!(!valid_drops(&pile));
    }
}
