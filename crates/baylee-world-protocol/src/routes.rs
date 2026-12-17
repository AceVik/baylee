//! Public road graph. A row is one bit per neighbouring region. In contrast
//! to local exits the only coordinates here are public waypoints.
use crate::{Character, Exit, Point, Snapshot, Zone};
use serde::{Deserialize, Serialize};

const N: usize = Zone::ALL.len();
type Neighbours = u16;
const _: () = assert!(N <= Neighbours::BITS as usize);
const KNOWN: Neighbours = Neighbours::MAX >> (Neighbours::BITS as usize - N);

/// A bounded map of the links in the active package, in stable zone order.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RegionMap {
    links: [Neighbours; N],
    /// Inclusive ranges of authored opponents, including those respawning.
    levels: [(u8, u8); N],
    waypoints: [Option<Point>; N],
}

impl RegionMap {
    /// Build once from the directed exits in a checked world package.
    pub fn new(links: impl IntoIterator<Item = (Zone, Zone)>) -> Self {
        let mut rows = [0; N];
        for (from, to) in links {
            rows[from as usize] |= bit(to);
        }
        Self {
            links: rows,
            levels: [(0, 0); N],
            waypoints: [None; N],
        }
    }

    /// Attach the fixed landmarks of this package, never a user's discoveries.
    #[must_use]
    pub fn with_waypoints(mut self, sites: impl IntoIterator<Item = (Zone, Point)>) -> Self {
        for (zone, point) in sites {
            self.waypoints[zone as usize] = Some(point);
        }
        self
    }

    /// Public landing point, if the map includes a landmark for this region.
    #[must_use]
    pub fn waypoint(&self, zone: Zone) -> Option<Point> {
        self.waypoints[zone as usize]
    }

    /// Summarise the pack, independently of live actor visibility.
    #[must_use]
    pub fn with_levels(mut self, enemies: impl IntoIterator<Item = (Zone, u8)>) -> Self {
        for (zone, level) in enemies {
            let (low, high) = &mut self.levels[zone as usize];
            *low = if *low == 0 { level } else { (*low).min(level) };
            *high = (*high).max(level);
        }
        self
    }

    /// A district without opponents has no combat level.
    #[must_use]
    pub fn levels(self, zone: Zone) -> Option<(u8, u8)> {
        let pair = self.levels[zone as usize];
        (pair != (0, 0)).then_some(pair)
    }

    /// The reference map for UI previews and test fixtures. Live maps come
    /// from the coordinator, including realms using an older package.
    #[must_use]
    pub fn starter() -> Self {
        use Zone::{
            Bloom, Capital, Dungeon, Fen, Forest, Frost, Gorge, Harbor, Meadow, Ridge, Summit, Town,
        };
        Self::new(
            [
                (Town, Forest),
                (Forest, Dungeon),
                (Town, Meadow),
                (Forest, Fen),
                (Meadow, Fen),
                (Fen, Ridge),
                (Meadow, Capital),
                (Ridge, Capital),
                (Capital, Harbor),
                (Ridge, Frost),
                (Frost, Gorge),
                (Gorge, Bloom),
                (Bloom, Summit),
                (Summit, Capital),
                (Ridge, Bloom),
            ]
            .into_iter()
            .flat_map(|(a, b)| [(a, b), (b, a)]),
        )
    }

    /// The highlands first appear in v4, which also opens the older
    /// outskirts. Earlier packages retain their original playable squares.
    #[must_use]
    pub fn radius(self, zone: Zone) -> i16 {
        if self.contains(Zone::Frost) {
            zone.radius()
        } else {
            crate::Point::COMPACT
        }
    }

    /// All inhabited regions have at least one exit, even in old packages.
    #[must_use]
    pub fn contains(self, zone: Zone) -> bool {
        self.links[zone as usize] != 0
    }

    /// Whether a traveller can cross directly between the regions.
    #[must_use]
    pub fn links(self, from: Zone, to: Zone) -> bool {
        self.links[from as usize] & bit(to) != 0
    }

    /// First gate on a shortest path. Prefer stable zone order on a tie.
    /// No allocation and no client authority over movement or handoffs.
    #[must_use]
    pub fn next(self, from: Zone, to: Zone) -> Option<Zone> {
        if from == to || !self.contains(from) || !self.contains(to) {
            return None;
        }
        // Expand backwards one shell at a time through reciprocal gates.
        let mut reached = bit(to);
        loop {
            let options = self.links[from as usize] & reached;
            if options != 0 {
                return Zone::ALL.get(options.trailing_zeros() as usize).copied();
            }
            let previous = reached;
            for zone in Zone::ALL {
                if previous & bit(zone) != 0 {
                    reached |= self.links[zone as usize];
                }
            }
            if reached == previous {
                return None;
            }
        }
    }

    pub(crate) fn agrees(self, here: Zone, exits: &[Exit]) -> bool {
        let local = exits.iter().fold(0, |row, gate| row | bit(gate.to));
        self.links.iter().all(|row| row & !KNOWN == 0)
            && self.links[here as usize] == local
            && self.contains(Zone::Town)
            && Zone::ALL.into_iter().all(|a| {
                !self.links(a, a)
                    && self
                        .waypoint(a)
                        .is_none_or(|point| self.contains(a) && point.within(self.radius(a)))
                    && self.levels(a).is_none_or(|(lo, hi)| {
                        self.contains(a) && lo > 0 && lo <= hi && hi <= crate::rpg::MAX_LEVEL
                    })
                    && Zone::ALL
                        .into_iter()
                        .all(|b| self.links(a, b) == self.links(b, a))
                    && (a == Zone::Town || !self.contains(a) || self.next(Zone::Town, a).is_some())
            })
    }
}

fn bit(zone: Zone) -> Neighbours {
    1 << (zone as usize)
}

impl Snapshot {
    /// The active realm always publishes a site. Link-only maps used by
    /// local previews fall back to their primary entrance.
    #[must_use]
    pub fn waypoint(&self) -> Point {
        self.routes.waypoint(self.me.zone).unwrap_or(self.exit)
    }
}

/// Owner-only discoveries. Bits are assigned in append-only Zone order.
/// A former destination can remain saved while its region is offline.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Waypoints(Neighbours);

impl Waypoints {
    // Keep the old binary encoding of unchanged pending battle receipts.
    pub(crate) fn empty(&self) -> bool {
        self.0 == 0
    }

    pub(crate) fn valid(self) -> bool {
        self.0 & !KNOWN == 0
    }
}

impl Character {
    /// Every hero starts in town. Legacy saves also retain the region
    /// where the hero is standing even before their next checkpoint.
    #[must_use]
    pub fn has_waypoint(&self, zone: Zone) -> bool {
        zone == Zone::Town || zone == self.zone || self.rpg.waypoints.0 & bit(zone) != 0
    }

    /// Mark a verified arrival on the candidate hero before the realm
    /// commits the handoff. No command accepts a set of discoveries.
    pub fn discover_waypoint(&mut self, zone: Zone) -> bool {
        let before = self.rpg.waypoints.0;
        self.rpg.waypoints.0 |= bit(zone);
        self.rpg.waypoints.0 != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Point;
    use Zone::*;

    #[test]
    fn discoveries_and_landing_sites_are_bounded_by_their_own_domains() {
        assert!(Waypoints::default().empty());
        assert!(Waypoints(KNOWN).valid());
        assert!(!Waypoints(1 << 15).valid());
        // A saved discovery can outlive a removed zone. The live atlas
        // must never offer a landing there, even at a valid coordinate.
        let map = RegionMap::new([(Town, Forest), (Forest, Town)]);
        let exits = [Exit {
            to: Forest,
            at: Point::default(),
            edge: Point::default(),
        }];
        for (zone, x, valid) in [(Town, 240, true), (Forest, -241, false), (Summit, 0, false)] {
            let sites = map.with_waypoints([(zone, Point { x, z: 0 })]);
            assert_eq!(sites.agrees(Town, &exits), valid);
        }
    }

    #[test]
    fn every_destination_has_a_finite_shortest_walk() {
        let map = RegionMap::starter();
        assert_eq!(map.next(Town, Harbor), Some(Meadow));
        assert_eq!(map.next(Harbor, Ridge), Some(Capital));
        assert_eq!(map.next(Ridge, Dungeon), Some(Fen));
        for (i, start) in Zone::ALL.into_iter().enumerate() {
            assert_eq!(start as usize, i);
            for end in Zone::ALL {
                let mut at = start;
                for _ in 0..N {
                    let Some(next) = map.next(at, end) else { break };
                    assert!(map.links(at, next));
                    at = next;
                }
                assert_eq!(at, end);
            }
        }
    }

    #[test]
    fn outdoor_bounds_follow_the_package_and_spare_bits_cannot_define_unknown_zones() {
        let full = RegionMap::starter();
        let old = RegionMap::new([(Town, Forest), (Forest, Town)]);
        for zone in Zone::ALL {
            assert_eq!(old.radius(zone), 240);
            assert_eq!(
                full.radius(zone),
                if zone.is_wilderness() { 480 } else { 240 }
            );
        }
        let mut bad = old;
        bad.links[Forest as usize] |= 1 << 15;
        let exit = Exit {
            at: Point::default(),
            edge: Point::default(),
            to: Forest,
        };
        assert!(old.agrees(Town, &[exit]));
        assert!(!bad.agrees(Town, &[exit]));
        assert!(Point { x: -480, z: 480 }.in_bounds());
        assert!(!Point { x: -481, z: 0 }.in_bounds());
        assert!(!Point::default().within(i16::MIN));
    }

    #[test]
    fn ranges_follow_the_pack_and_are_checked_at_the_boundary() {
        let exits = [Exit {
            to: Forest,
            at: Point::default(),
            edge: Point::default(),
        }];
        let map = RegionMap::new([(Town, Forest), (Forest, Town)]).with_levels([
            (Forest, 5),
            (Forest, 1),
            (Forest, 8),
            (Forest, 3),
        ]);
        assert_eq!(map.levels(Forest), Some((1, 8)));
        assert_eq!(map.levels(Town), None);
        assert!(map.agrees(Town, &exits));
        assert!(!map.with_levels([(Meadow, 1)]).agrees(Town, &exits));
        assert!(!map.with_levels([(Forest, 255)]).agrees(Town, &exits));
    }

    #[test]
    fn old_worlds_omit_unknown_districts_and_reject_corrupt_graphs() {
        let exits = [Exit {
            to: Forest,
            at: Point::default(),
            edge: Point::default(),
        }];
        let old = [(Town, Forest), (Forest, Town)];
        let map = RegionMap::new(old);
        assert!(map.agrees(Town, &exits));
        assert_eq!(map.next(Forest, Town), Some(Town));
        assert_eq!(map.next(Town, Capital), None);
        assert!(!map.agrees(Forest, &exits));
        for extra in [
            [(Forest, Fen), (Forest, Fen)],
            [(Fen, Ridge), (Ridge, Fen)],
            [(Forest, Forest); 2],
        ] {
            let suspect = RegionMap::new(old.into_iter().chain(extra));
            assert!(!suspect.agrees(Town, &exits));
        }
    }
}
