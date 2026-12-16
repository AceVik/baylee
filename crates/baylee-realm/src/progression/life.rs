//! Settlement is computed from the durable reservation. A retried or offline
//! result sees the same gear, deck, talents, enemy settings and entry life.

use baylee_world_engine::{Loot, World};
use baylee_world_protocol::{Character, Item, Notice, Outcome, Zone, rpg};
use uuid::Uuid;

pub(crate) fn rest(c: &mut Character) -> Result<(), Notice> {
    if c.zone != Zone::Town {
        return Err(Notice::Unavailable);
    }
    c.set_life(c.max_life(), 0);
    Ok(())
}

pub(crate) fn consume(c: &mut Character, slot: u8, item: Item) -> Result<(), Notice> {
    let healing = item.healing().ok_or(Notice::Unavailable)?;
    let life = c.current_life();
    if life == c.max_life() || !c.withdraw(slot, item, 1) {
        return Err(Notice::Unavailable);
    }
    c.set_life(life.saturating_add(healing), c.rpg.recovery);
    Ok(())
}

/// Increasing the cap cannot be used to heal the hero. Finish any battle
/// recovery first, using the pre-level cap and pre-level constitution.
pub(super) fn advance(c: &mut Character, xp: u32) {
    let life = c.current_life();
    c.rpg.xp = c.rpg.xp.saturating_add(xp).min(rpg::MAX_XP);
    c.set_life(life, c.rpg.recovery);
}

/// Shared by the personal risk preview and the actual encounter. The latter
/// uses only the frozen loot, even if a different pack is loaded on recovery.
fn rewards(c: &Character, tier: u8, loot: Option<Loot>, eliminated: bool) -> (u8, u32, u8) {
    let level = loot
        .and_then(|row| row.level)
        .unwrap_or_else(|| rpg::enemy_level(tier));
    let base_xp = loot
        .and_then(|row| row.xp)
        .map_or_else(|| rpg::victory_xp(tier), u32::from);
    let base_risk = loot
        .and_then(|row| row.risk)
        .unwrap_or_else(|| rpg::risk(tier));
    (
        level,
        c.encounter_xp(base_xp, level, eliminated),
        c.adjusted_risk(base_risk),
    )
}

pub(crate) fn encounter_rewards(world: &World, c: &Character, id: u16) -> (u16, u8, u32, u8) {
    let (level, xp, risk) = rewards(c, world.tier(id), world.loot(id), false);
    (id, level, xp, risk)
}

fn respawn(world: &World, c: &mut Character) {
    // Each zone owns a walkable spawn. Staying in the reserved region avoids
    // overfilling a town or relying on a live transfer during offline recovery.
    c.at = world.zone(c.zone).spawn;
    c.portal = None;
    c.gold -= c.gold / 20;
    c.set_life(c.max_life(), 0);
}

pub(crate) fn settle(
    world: &World,
    c: &mut Character,
    result: Outcome,
    loot: Option<Loot>,
    encounter: Uuid,
    final_life: Option<i32>,
    eliminated: bool,
) -> Notice {
    if matches!(result, Outcome::Aborted | Outcome::Active) {
        return Notice::Interrupted;
    }
    let tier = loot.and_then(|row| row.tier).unwrap_or(0);
    let (_, xp, risk) = rewards(c, tier, loot, eliminated);
    // COMPAT(world v9): a result archived before seat life was recorded
    // cannot tell us how much life to carry over. Leave the hero's life alone.
    if let Some(end) = final_life {
        let next = c.battle_life(result, end, risk);
        if next.life == 0 {
            respawn(world, c);
        } else {
            c.set_life(next.life, next.recovery);
        }
    }
    let notice = super::reward(world, c, result, loot, encounter);
    if result == Outcome::Victory {
        advance(c, xp);
    }
    notice
}

#[cfg(test)]
mod tests;
