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
    fights.sort_by_key(|row| (row.level, row.id));
    fights
}

#[test]
fn each_ancestry_can_unlock_the_first_deck_expansion_through_combat_alone() {
    let world = World::builtin().unwrap();
    for people in People::PLAYABLE {
        let appearance = Appearance {
            people,
            ..Default::default()
        };
        let mut hero = create(appearance, 0, world.zone(Zone::Town).spawn).unwrap();
        crate::player::convert_decks(&mut hero);
        for (zone, levels) in [
            (Zone::Meadow, 1..=3),
            (Zone::Fen, 4..=6),
            (Zone::Ridge, 7..=10),
        ] {
            hero = crate::progression::portal::trail(&world, &hero, zone).unwrap();
            let fights = opponents(&world, zone);
            for level in levels {
                assert!(
                    fights.iter().any(|row| row.level == Some(level)),
                    "missing level {level}"
                );
            }
            for loot in fights {
                hero.at = loot.site.unwrap();
                let before = hero.rpg.xp;
                let (_, level, xp, _) = encounter_rewards(&world, &hero, loot.id);
                assert_eq!(Some(level), loot.level);
                let life = hero.current_life();
                let notice = settle(
                    &world,
                    &mut hero,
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
        }
        assert!(hero.completed.is_empty() && hero.active.is_none());
        assert!(
            hero.level() >= 10,
            "{people:?} finished at level {}",
            hero.level()
        );
        assert!(expedition::expand(&hero, 0, 60).is_some());
    }
}
