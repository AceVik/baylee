//! Resolve escorts first, then nearby defenders in stable distance order.
//! Never pull a quest target, a stronger enemy or another outstanding
//! challenge into an unrelated encounter by proximity.
use crate::realm::Realm;
use baylee_world_engine::{Loot, World};
use baylee_world_protocol::{Notice, NpcRole, Point, Reinforcement, Rival};
use std::collections::BTreeMap;

const SUPPORT_RANGE: i64 = 110;

fn roster(
    world: &World,
    positions: &BTreeMap<u16, Point>,
    loot: &Loot,
    heroes: usize,
    free: impl Fn(u16) -> bool,
) -> Result<Vec<u16>, Notice> {
    let (zone, npc) = world.npc(loot.id).ok_or(Notice::Unavailable)?;
    let area = world.zone(zone);
    let site = loot.site.unwrap_or(npc.at);
    let mut ids: Vec<_> = loot.enemies().skip(1).filter(|&id| free(id)).collect();
    // Authored teams can outnumber a lone adventurer. Ad-hoc assistance
    // is limited to matching the number of committed heroes.
    let slots = heroes.saturating_sub(ids.len() + 1).min(3 - ids.len());
    if slots > 0 {
        let mut closest = Vec::new();
        for peer in &area.npcs {
            if peer.role != NpcRole::Enemy
                || peer.id == loot.id
                || ids.contains(&peer.id)
                || !free(peer.id)
                || world.tier(peer.id) > world.tier(loot.id)
                || world.quests().iter().any(|q| q.enemy == Some(peer.id))
                || world
                    .loot(peer.id)
                    .is_some_and(|row| row.enemies().count() > 1)
            {
                continue;
            }
            let at = positions.get(&peer.id).copied().unwrap_or(peer.at);
            let distance = at.distance_squared(site);
            if distance <= SUPPORT_RANGE.pow(2) && area.traversable(at, site) {
                closest.push((distance, peer.id));
            }
        }
        closest.sort_unstable();
        ids.extend(closest.into_iter().take(slots).map(|(_, id)| id));
    }
    Ok(ids)
}

impl Realm<'_> {
    pub(super) fn support(
        &self,
        loot: &mut Loot,
        heroes: usize,
    ) -> Result<Vec<Reinforcement>, Notice> {
        if !self.available(loot.id) {
            return Err(Notice::Unavailable);
        }
        let ids = roster(self.world, &self.positions, loot, heroes, |id| {
            self.available(id) && !self.groups.pending_enemy(id)
        })?;
        loot.reinforcements = [0; 3];
        loot.reinforcements[..ids.len()].copy_from_slice(&ids);
        ids.into_iter()
            .map(|id| {
                let (zone, npc) = self.world.npc(id).ok_or(Notice::Unavailable)?;
                Ok(Reinforcement {
                    rival: Rival {
                        zone,
                        name: npc.name.clone(),
                    },
                    tier: self.world.tier(id),
                    enemy: self
                        .world
                        .loot(id)
                        .ok_or(Notice::Unavailable)?
                        .enemy_setup(),
                })
            })
            .collect()
    }
}

#[test]
fn escorts_and_nearby_support_use_available_real_opponents() {
    let world = World::builtin().unwrap();
    let positions = BTreeMap::new();
    let boss = world.loot(24).unwrap();
    assert_eq!(
        roster(&world, &positions, &boss, 1, |_| true).unwrap(),
        [22]
    );
    assert!(
        roster(&world, &positions, &boss, 1, |_| false)
            .unwrap()
            .is_empty()
    );
    let forest = world.loot(9).unwrap();
    assert!(
        roster(&world, &positions, &forest, 1, |_| true)
            .unwrap()
            .is_empty()
    );
    let positions = BTreeMap::from([(8, Point { x: 0, z: -104 })]);
    assert_eq!(
        roster(&world, &positions, &forest, 4, |_| true).unwrap(),
        [8]
    );
    assert!(
        roster(&world, &positions, &forest, 4, |id| id != 8)
            .unwrap()
            .is_empty()
    );
}
