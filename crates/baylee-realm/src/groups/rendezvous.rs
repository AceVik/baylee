//! A party member may lend a hand within twelve metres, on the same side
//! of any wall. Destination checks use the same swept geometry as walking.
use crate::realm::Realm;
use baylee_world_engine::ZoneSpec;
use baylee_world_protocol::{Notice, Point};
use uuid::Uuid;

const RANGE: i64 = 120;

fn close(host: Point, from: Point) -> bool {
    host.distance_squared(from) <= RANGE.pow(2)
}

fn within(area: &ZoneSpec, host: Point, from: Point) -> bool {
    close(host, from) && area.traversable(from, host) && area.crossing(from, host).is_none()
}

fn landing(area: &ZoneSpec, host: Point, from: Point, occupied: &[Point]) -> Option<Point> {
    if !within(area, host, from) {
        return None;
    }
    // Prefer a distinct nearby spot. In a narrow pass the host's already
    // validated position is safe even when the ring of offsets is blocked.
    for (x, z) in [
        (0, 10),
        (10, 0),
        (0, -10),
        (-10, 0),
        (8, 8),
        (8, -8),
        (-8, 8),
        (-8, -8),
    ] {
        let at = Point {
            x: host.x + x,
            z: host.z + z,
        };
        if !occupied.contains(&at)
            && area.traversable(host, at)
            && area.traversable(from, at)
            && area.crossing(host, at).is_none()
            && area.crossing(from, at).is_none()
        {
            return Some(at);
        }
    }
    Some(host)
}

impl Realm<'_> {
    pub(crate) fn joinable(&self, host: Uuid, guest: Uuid) -> Result<(), Notice> {
        let a = self.players.get(&host).ok_or(Notice::Party)?;
        let b = self.players.get(&guest).ok_or(Notice::Party)?;
        if host == guest || !self.groups.roster(host).contains(&guest) {
            return Err(Notice::Party);
        }
        if b.busy
            || self.trade(guest).is_some()
            || self.stories.speaker(guest).is_some()
            || self.groups.proposed(guest).is_some()
        {
            return Err(Notice::Busy);
        }
        if a.c.zone != b.c.zone || !within(self.world.zone(a.c.zone), a.c.at, b.c.at) {
            return Err(Notice::TooFar);
        }
        Ok(())
    }

    /// Only accepted guests are moved. Mark their new positions dirty for
    /// the ordinary pre-reservation checkpoint, in the same order as seats.
    pub(crate) fn gather(&mut self, host: Uuid, candidates: &[Uuid]) -> Vec<Uuid> {
        let origin = self.players[&host].c.at;
        let area = self.world.zone(self.players[&host].c.zone);
        let mut occupied = vec![origin];
        let mut team = vec![host];
        for &guest in candidates {
            if let Err(reason) = self.joinable(host, guest) {
                if self.players.contains_key(&guest) {
                    self.notify(guest, reason);
                }
                continue;
            }
            let p = self.players.get_mut(&guest).expect("checked guest");
            if let Some(at) = landing(area, origin, p.c.at, &occupied) {
                occupied.push(at);
                team.push(guest);
                p.dirty |= p.c.at != at;
                p.c.at = at;
            }
        }
        team
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_engine::World;
    use baylee_world_protocol::Zone;

    #[test]
    fn guests_cannot_cross_walls_or_reach_a_distant_encounter() {
        let world = World::builtin().unwrap();
        let area = world.zone(Zone::Town);
        let host = Point { x: -18, z: 12 };
        let blocked = Point { x: 18, z: 12 };
        assert!(area.walkable(host) && area.walkable(blocked));
        assert!(landing(area, host, blocked, &[]).is_none());
        assert!(close(host, Point { x: 102, z: 12 }));
        assert!(!close(host, Point { x: 103, z: 12 }));
    }

    #[test]
    fn full_team_arrives_on_distinct_walkable_ground_within_one_step() {
        let world = World::builtin().unwrap();
        let area = world.zone(Zone::Forest);
        let host = Point { x: -24, z: 33 };
        let from = Point { x: -55, z: 33 };
        let mut occupied = vec![host];
        for _ in 0..3 {
            let at = landing(area, host, from, &occupied).unwrap();
            assert!(area.walkable(at) && area.traversable(host, at));
            assert!(host.distance_squared(at) <= 12_i64.pow(2));
            assert!(!occupied.contains(&at));
            occupied.push(at);
        }
    }
}
