//! Project live reservations by public character ID. A spectator can name
//! only a hero, never a game, seat, account or reservation.
use super::{Notice, NpcRole, Realm, RealmOut, Reservation, Spawns};
use crate::{groups::Groups, realm::Player};
use baylee_world_engine::{World, ZoneSpec};
use baylee_world_protocol::{Arena, Npc, Point, Zone};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[cfg(test)]
mod tests;

// Derive both visibility and authorization from the same live roster. Seat
// order comes from the durable reservation even when sessions are replaced.
fn arenas<'a>(
    world: &'a World,
    players: &'a BTreeMap<Uuid, Player>,
    pending: &'a BTreeMap<Uuid, Reservation>,
    zone: Zone,
) -> impl Iterator<Item = (Uuid, Arena)> + 'a {
    let active: BTreeMap<_, _> = players
        .values()
        .filter(|p| p.busy && p.c.zone == zone)
        .map(|p| (p.identity.owner.as_str(), p.c.id))
        .collect();
    let reservations = (!active.is_empty()).then_some(pending);
    reservations
        .into_iter()
        .flatten()
        .filter_map(move |(&id, reservation)| {
            let players: Vec<_> = reservation
                .owners
                .iter()
                .filter_map(|owner| active.get(owner.as_str()).copied())
                .collect();
            if players.is_empty() {
                return None;
            }
            let mut arena = Arena {
                players,
                enemy: None,
                reinforcements: Vec::new(),
            };
            if reservation.duel {
                return (reservation.owners.len() == 2).then_some((id, arena));
            }
            let loot = reservation.loot?;
            // Content may have changed during recovery. Never advertise a
            // missing opponent or point spectators at a different zone.
            if !loot.enemies().all(|enemy| {
                world
                    .npc(enemy)
                    .is_some_and(|(z, npc)| z == zone && npc.role == NpcRole::Enemy)
            }) {
                return None;
            }
            arena.enemy = Some(loot.id);
            arena.reinforcements = loot.enemies().skip(1).collect();
            Some((id, arena))
        })
}

fn watch_target(
    world: &World,
    players: &BTreeMap<Uuid, Player>,
    pending: &BTreeMap<Uuid, Reservation>,
    groups: &Groups,
    session: Uuid,
    hero: Uuid,
) -> Option<Uuid> {
    let viewer = players.get(&session)?;
    let (&target, fighter) = players.iter().find(|(_, p)| p.c.id == hero)?;
    if viewer.busy
        || session == target
        || !fighter.busy
        || groups.proposed(session).is_some()
        || (viewer.c.zone != fighter.c.zone && !groups.roster(session).contains(&target))
    {
        return None;
    }
    arenas(world, players, pending, fighter.c.zone)
        .find_map(|(id, arena)| arena.players.contains(&hero).then_some(id))
}

fn project_npcs(
    area: &ZoneSpec,
    arenas: &[Arena],
    spawns: &Spawns,
    positions: &BTreeMap<u16, Point>,
) -> Vec<Npc> {
    let fighting: BTreeSet<_> = arenas
        .iter()
        .flat_map(|arena| {
            arena
                .enemy
                .into_iter()
                .chain(arena.reinforcements.iter().copied())
        })
        .collect();
    area.npcs
        .iter()
        .filter_map(|npc| {
            let at = if fighting.contains(&npc.id) {
                // Patrols keep moving on the worker. Their hidden frames
                // must never move a reserved enemy out of its arena.
                spawns.site(npc.id).filter(|&p| area.walkable(p))
            } else if spawns.available(npc.id) {
                positions.get(&npc.id).copied()
            } else {
                return None;
            };
            Some(Npc {
                at: at.unwrap_or(npc.at),
                ..npc.clone()
            })
        })
        .collect()
}

impl Realm<'_> {
    pub(crate) fn watch(&mut self, session: Uuid, hero: Uuid) -> Result<(), Notice> {
        if self.trade(session).is_some() {
            return Err(Notice::WatchUnavailable);
        }
        let encounter = watch_target(
            self.world,
            &self.players,
            &self.pending,
            &self.groups,
            session,
            hero,
        )
        .ok_or(Notice::WatchUnavailable)?;
        // Watching does not reserve a seat, withdraw the avatar or suspend
        // enemy aggression. The gateway rechecks the table is still live.
        self.stop_walk(session);
        self.stories.interrupt_dialogue(session);
        self.out.push(RealmOut::Watch { session, encounter });
        Ok(())
    }

    pub(crate) fn battlefield(&self, zone: Zone) -> (Vec<Arena>, Vec<Npc>) {
        let arenas: Vec<_> = arenas(self.world, &self.players, &self.pending, zone)
            .map(|(_, arena)| arena)
            .collect();
        let npcs = project_npcs(
            self.world.zone(zone),
            &arenas,
            &self.spawns,
            &self.positions,
        );
        (arenas, npcs)
    }
}
