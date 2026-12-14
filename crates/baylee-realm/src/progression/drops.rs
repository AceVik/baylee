//! A victory and all its private ground drops commit in the same character
//! snapshot. Picking up one commits the grant and the consumed ID together.

use baylee_world_engine::{Loot, World, ZoneSpec};
use baylee_world_protocol::{Character, DROP_LIMIT, GroundDrop, Notice, Point, Prize, decks, near};
use sha2::{Digest, Sha256};
use uuid::Uuid;

// Keep the encounter's UUIDv7 timestamp and derive independent random bits
// for each seat and roll. A coordinator recovering a pending encounter gets
// byte-identical awards, even if the gateway resends its outcome.
fn roll(encounter: Uuid, character: Uuid, slot: u8) -> (Uuid, u32) {
    let bytes = Sha256::new()
        .chain_update(b"baylee/realm/drop/v1")
        .chain_update(encounter.as_bytes())
        .chain_update(character.as_bytes())
        .chain_update([slot])
        .finalize();
    let mut id = *encounter.as_bytes();
    id[6..].copy_from_slice(&bytes[..10]);
    id[6] = 0x70 | (id[6] & 0x0f);
    id[8] = 0x80 | (id[8] & 0x3f);
    let random = u32::from_be_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]);
    (Uuid::from_bytes(id), random)
}

// Prefer reachable ground on either side of the enemy. Leave a metre
// between drops so even neighbouring objects can be clicked independently.
fn location(area: &ZoneSpec, c: &Character, origin: Point) -> Point {
    let directions = [(-10, 5), (10, 5), (0, -11), (0, 11), (-10, -6), (10, -6)];
    for radius in 1..=2 {
        for (x, z) in directions {
            let at = Point {
                x: origin.x + radius * x,
                z: origin.z + radius * z,
            };
            if area.traversable(origin, at)
                && area.crossing(origin, at).is_none()
                && c.drops
                    .iter()
                    .all(|other| other.zone != c.zone || other.at.distance_squared(at) >= 100)
            {
                return at;
            }
        }
    }
    origin
}

// Sample actual copies in the house list. Prefer unfinished playsets, then
// tradable copies. Reserve space for any copies still on the ground.
fn card(c: &Character, tier: u8, random: u32) -> Option<Prize> {
    let foe = decks::enemy_starter(tier, c.starter)?;
    let list = decks::starter(foe, false)?;
    let mut reserved = c.clone();
    for drop in &c.drops {
        if let Prize::Card(index) = drop.prize {
            reserved.grant_card(index);
        }
    }
    let owned = decks::owned(&reserved);
    let mut eligible = Vec::new();
    let mut needed = Vec::new();
    for (index, count) in list.into_iter().enumerate() {
        if count == 0 || matches!(decks::CARDS[index], "Forest" | "Plains" | "Island") {
            continue;
        }
        let key = u16::try_from(index).ok()?;
        if decks::can_grant(&reserved, key) {
            let pool = if owned[index] < 4 {
                &mut needed
            } else {
                &mut eligible
            };
            pool.extend(std::iter::repeat_n(Prize::Card(key), usize::from(count)));
        }
    }
    let eligible = if needed.is_empty() { eligible } else { needed };
    let index = (u64::from(random) * eligible.len() as u64) >> 32;
    eligible.get(usize::try_from(index).ok()?).copied()
}

pub(super) fn scatter(world: &World, c: &mut Character, loot: Loot, encounter: Uuid) {
    let area = world.zone(c.zone);
    let origin = loot
        .site
        .or_else(|| world.npc(loot.id).map(|(_, n)| n.at))
        .filter(|&at| area.walkable(at))
        .unwrap_or(area.spawn);
    let (main_id, _) = roll(encounter, c.id, 0);
    let (bonus_id, extra) = roll(encounter, c.id, 1);
    let (card_id, pick) = roll(encounter, c.id, 2);
    let tier = loot.tier.unwrap_or_else(|| world.tier(loot.id));
    for (id, prize) in [
        (main_id, loot.gear.map(Prize::Gear)),
        (card_id, card(c, tier, pick)),
        (bonus_id, loot.roll(extra).map(Prize::Gear)),
    ] {
        let Some(prize) = prize else { continue };
        if let Prize::Gear(item) = prize {
            if id == main_id
                && !item.stackable()
                && (c.inventory.contains(&item) || c.drops.iter().any(|d| d.prize == prize))
            {
                continue;
            }
            // Preserve every earlier unclaimed drop. When there is no space
            // for a new item, issue its ordinary sale price immediately.
            if c.drops.len() >= DROP_LIMIT {
                c.gold = c.gold.saturating_add(u32::from(item.value()));
                continue;
            }
        }
        if c.drops.len() < DROP_LIMIT {
            c.drops.push(GroundDrop {
                id,
                zone: c.zone,
                at: location(area, c, origin),
                prize,
            });
        }
    }
}

pub(crate) fn pickup(world: &World, c: &mut Character, id: Uuid) -> Result<(), Notice> {
    let index = c
        .drops
        .iter()
        .position(|d| d.id == id)
        .ok_or(Notice::Unavailable)?;
    let drop = c.drops[index];
    if drop.zone != c.zone || !near(c.at, drop.at) || !world.zone(c.zone).traversable(c.at, drop.at)
    {
        return Err(Notice::TooFar);
    }
    match drop.prize {
        Prize::Gear(item) => {
            if !c.grant(item) {
                return Err(Notice::BagFull);
            }
        }
        Prize::Card(index) => {
            if !c.grant_card(index) {
                return Err(Notice::Owned);
            }
        }
    }
    c.drops.remove(index);
    Ok(())
}

/// Rescue saved pickups that would otherwise be inaccessible after a pack edit.
pub(crate) fn restore(world: &World, c: &mut Character) -> bool {
    let mut moved = false;
    for drop in &mut c.drops {
        if !world.regions().contains(&drop.zone) || !world.zone(drop.zone).walkable(drop.at) {
            drop.zone = c.zone;
            drop.at = c.at;
            moved = true;
        }
    }
    moved
}

#[cfg(test)]
mod tests;
