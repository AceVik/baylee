//! Test the shipped encounter payouts rather than a synthetic XP budget.
//! Each primary enemy pays out at most once in this tour. No repeat kills,
//! quest hand-ins, purchased boosts or borrowed party members are required.
use super::*;
use baylee_world_protocol::{NpcRole, decks::expedition};

fn opponents(world: &World, zone: Zone) -> Vec<Loot> {
    let mut fights: Vec<_> = world
        .zone(zone)
        .npcs
        .iter()
        .filter(|npc| npc.role == NpcRole::Enemy)
        .map(|npc| {
            let mut loot = world.loot(npc.id).unwrap();
            loot.site = Some(npc.at);
            loot.tier = Some(world.tier(npc.id));
            loot
        })
        .collect();
    fights.sort_by_key(|row| (row.level, row.xp, row.id));
    fights
}

fn win(world: &World, hero: &mut Character, loot: Loot) {
    hero.at = loot.site.unwrap();
    let before = hero.rpg.xp;
    let (_, level, xp, _) = encounter_rewards(world, hero, loot.id);
    assert_eq!(Some(level), loot.level);
    let life = hero.current_life();
    let notice = settle(
        world,
        hero,
        Outcome::Victory,
        Some(loot),
        Uuid::now_v7(),
        Some(i32::from(life)),
        false,
    );
    assert_eq!(notice, Notice::Victory);
    assert_eq!(hero.rpg.xp - before, xp);
    assert!(hero.valid());
}

#[test]
fn each_ancestry_can_reach_level_thirty_and_both_deck_upgrades_through_combat_alone() {
    let world = World::builtin().unwrap();
    for people in People::PLAYABLE {
        let appearance = Appearance {
            people,
            ..Default::default()
        };
        let mut hero = create(appearance, 0, world.zone(Zone::Town).spawn).unwrap();
        crate::player::convert_decks(&mut hero);
        for (zone, low, high) in [
            (Zone::Meadow, 1, 3),
            (Zone::Fen, 4, 6),
            (Zone::Ridge, 7, 10),
            (Zone::Frost, 11, 15),
            (Zone::Gorge, 16, 20),
            (Zone::Bloom, 21, 25),
            (Zone::Summit, 26, 30),
        ] {
            hero = crate::progression::portal::trail(&world, &hero, zone).unwrap();
            let fights = opponents(&world, zone);
            for level in low..=high {
                // Beyond the starter area, only the lowest-paying two
                // opponents per level should be needed to keep pace.
                let limit = if level <= 10 { 3 } else { 2 };
                let rank = fights.iter().filter(|row| row.level == Some(level));
                assert!(
                    rank.clone().count() >= 2,
                    "too few level {level} opponents in {zone:?}"
                );
                for &loot in rank.take(limit) {
                    win(&world, &mut hero, loot);
                }
            }
            assert!(
                hero.level() >= high,
                "{people:?} finished {zone:?} at level {} instead of {high}",
                hero.level()
            );
            if matches!(high, 10 | 25) {
                let size = expedition::max_size(high);
                hero.decks[0] = expedition::expand(&hero, 0, size).unwrap().to_vec();
                assert!(hero.valid());
            }
        }
        assert!(hero.completed.is_empty() && hero.active.is_none());
        assert_eq!(expedition::size(&hero.decks[0]), Some(80));
    }
}
