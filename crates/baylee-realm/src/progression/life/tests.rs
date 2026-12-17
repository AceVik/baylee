use super::*;
use crate::progression::{accept, complete, create};
use baylee_world_protocol::{Appearance, Item, People, Point, Zone};

mod frontier;

fn traveller() -> Character {
    create(Appearance::default(), 0, Point::default()).unwrap()
}

#[test]
fn delayed_talent_actions_cannot_edit_the_new_active_deck() {
    use crate::progression::progress;
    use rpg::{Progress, Talent, TalentEdit};
    let mut hero = traveller();
    advance(&mut hero, rpg::xp_for(2));
    let learn = Progress::Talent(TalentEdit::Learn(Talent::Foresight));
    let focus = Progress::Talent(TalentEdit::Toggle(Talent::Foresight));
    progress(&mut hero, 0, learn).unwrap();
    hero.starter = 1;
    let before = hero.clone();
    for slot in [0, 2, u8::MAX] {
        assert_eq!(progress(&mut hero, slot, focus), Err(Notice::Unavailable));
        assert_eq!(hero, before);
    }
    progress(&mut hero, 1, focus).unwrap();
    assert_eq!(hero.rpg.talents.opening(0).scry, 0);
    assert_eq!(hero.rpg.talents.opening(1).scry, 1);
    assert!(hero.valid());
}

#[test]
fn talent_path_uses_earned_points_and_checks_the_actual_deck() {
    use crate::progression::progress;
    use rpg::{Progress, Talent, TalentEdit};
    let mut hero = traveller();
    advance(&mut hero, rpg::xp_for(4));
    let learn = |node| Progress::Talent(TalentEdit::Learn(node));
    assert_eq!(
        progress(&mut hero, 0, learn(Talent::Bond)),
        Err(Notice::Unavailable)
    );
    for node in [Talent::Provisions, Talent::Companion, Talent::Bond] {
        progress(&mut hero, 0, learn(node)).unwrap();
    }
    let permanent = |card| Progress::Talent(TalentEdit::Permanent(card));
    progress(&mut hero, 0, permanent(2)).unwrap();
    assert_eq!(hero.rpg.talents.focused(0), rpg::FOCUS_LIMIT);
    assert_eq!(hero.rpg.talents.opening(0).permanent, Some(2));
    let saved = hero.clone();
    for edit in [
        learn(Talent::Hardy),
        permanent(14),
        Progress::Talent(TalentEdit::Toggle(Talent::Provisions)),
        Progress::Talent(TalentEdit::Refund(Talent::Companion)),
    ] {
        assert_eq!(progress(&mut hero, 0, edit), Err(Notice::Unavailable));
        assert_eq!(hero, saved);
    }
    assert!(hero.valid());
}

#[test]
fn supplies_heal_from_the_expected_slot_without_wasting_a_charge_at_full_life() {
    for (item, healing) in [
        (Item::Beeswax, 1),
        (Item::MoonPetal, 2),
        (Item::FirePlume, 4),
    ] {
        let mut hero = traveller();
        assert!(hero.grant(item));
        assert!(hero.grant(item));
        assert!(hero.grant(Item::Band));
        hero.set_life(1, 6);
        let before = hero.clone();
        for (slot, wrong_item) in [(1, Item::Band), (1, item), (0, Item::Amber), (255, item)] {
            assert_eq!(
                consume(&mut hero, slot, wrong_item),
                Err(Notice::Unavailable)
            );
            assert_eq!(hero, before);
        }
        consume(&mut hero, 0, item).unwrap();
        assert_eq!(hero.current_life(), 1 + healing);
        assert_eq!(hero.rpg.recovery, if healing == 4 { 0 } else { 6 });
        assert_eq!(hero.bag[0].unwrap().count, 1);
        hero.set_life(hero.max_life() - 1, 6);
        consume(&mut hero, 0, item).unwrap();
        assert_eq!(hero.current_life(), hero.max_life());
        assert_eq!(hero.rpg.recovery, 0);
        assert!(!hero.inventory.contains(&item));
        assert!(hero.grant(item));
        let full = hero.clone();
        assert_eq!(consume(&mut hero, 0, item), Err(Notice::Unavailable));
        assert_eq!(hero, full);
    }
}

#[test]
fn net_healing_replenishes_tenths_and_never_grants_unbounded_life() {
    let mut hero = traveller();
    assert_eq!(hero.max_life(), 5);
    hero.set_life(3, 0);
    for (end, life, recovery) in [
        (i32::MIN, 2, 4),
        (0, 2, 4),
        (1, 2, 4),
        (2, 3, 4),
        (3, 4, 4),
        (4, 4, 6),
        (5, 4, 8),
        (8, 5, 0),
        (i32::MAX, 5, 0),
    ] {
        let next = hero.battle_life(Outcome::Victory, end, 2);
        assert_eq!((next.life, next.recovery), (life, recovery));
    }
    hero.set_life(1, 0);
    let healed = hero.battle_life(Outcome::Victory, i32::MAX, 3);
    assert_eq!((healed.life, healed.recovery), (3, 4));
    hero.set_life(1, 7);
    let recovered = hero.battle_life(Outcome::Victory, 1, 3);
    assert_eq!((recovered.life, recovered.recovery), (3, 1));
    assert!(hero.grant(Item::OracleEye));
    super::super::equip(&mut hero, Item::OracleEye, true).unwrap();
    hero.set_life(1, 0);
    let ordinary = hero.battle_life(Outcome::Victory, 1, 3);
    let amplified = hero.battle_life(Outcome::Victory, i32::MAX, 3);
    assert_eq!(amplified.life, ordinary.life + 2);
}

#[test]
fn winning_is_never_worse_than_conceding_and_loss_ignores_table_life() {
    for people in People::PLAYABLE {
        let mut hero = traveller();
        hero.appearance.people = people;
        for entry in 1..=hero.max_life() {
            hero.set_life(entry, 6);
            for risk in [1, 2, 3, 99] {
                let lost = hero.battle_life(Outcome::Defeat, i32::MAX, risk);
                assert_eq!(lost.life, entry.saturating_sub(risk));
                assert_eq!(lost, hero.battle_life(Outcome::Defeat, 0, risk));
                if lost.life > 0 {
                    assert_eq!(lost.recovery, hero.rpg.recovery);
                }
                for end in [0, 1, i32::from(entry), i32::MAX] {
                    let won = hero.battle_life(Outcome::Victory, end, risk);
                    assert!(won.life > 0 && won.life >= lost.life && won.life <= hero.max_life());
                }
            }
        }
    }
}

#[test]
fn only_a_terminal_loss_can_respawn_and_only_town_offers_free_rest() {
    let world = World::builtin().unwrap();
    let mut hero = traveller();
    hero.zone = Zone::Forest;
    hero.at = world.npc(7).unwrap().1.at;
    hero.gold = 81;
    hero.set_life(2, 9);
    let old = hero.clone();
    assert_eq!(rest(&mut hero), Err(Notice::Unavailable));
    let encounter = Uuid::now_v7();
    let loot = Some(Loot {
        risk: Some(2),
        ..Loot::standard(7)
    });
    for result in [Outcome::Aborted, Outcome::Active] {
        settle(&world, &mut hero, result, loot, encounter, Some(0), false);
        assert_eq!(hero, old);
    }
    settle(
        &world,
        &mut hero,
        Outcome::Defeat,
        loot,
        encounter,
        None,
        false,
    );
    assert_eq!(hero, old);
    settle(
        &world,
        &mut hero,
        Outcome::Draw,
        loot,
        encounter,
        Some(0),
        false,
    );
    assert_eq!((hero.current_life(), hero.rpg.recovery), (1, 9));
    assert_eq!(hero.at, old.at);
    settle(
        &world,
        &mut hero,
        Outcome::Defeat,
        loot,
        encounter,
        Some(20),
        true,
    );
    assert_eq!(hero.current_life(), hero.max_life());
    assert_eq!((hero.gold, hero.rpg.recovery, hero.rpg.xp), (77, 0, 0));
    assert_eq!(hero.at, world.zone(Zone::Forest).spawn);
    assert!(hero.valid());
    for zone in Zone::ALL {
        hero.zone = zone;
        hero.set_life(2, 3);
        if matches!(zone, Zone::Town | Zone::Capital | Zone::Harbor) {
            rest(&mut hero).unwrap();
            assert_eq!(hero.current_life(), hero.max_life());
            assert_eq!(hero.rpg.recovery, 0);
        } else {
            let before = hero.clone();
            assert_eq!(rest(&mut hero), Err(Notice::Unavailable));
            assert_eq!(hero, before);
        }
        assert_eq!(hero.gold, 77);
    }
}

#[test]
fn frozen_overrides_win_against_changed_pack_and_grant_xp_only_for_wins() {
    let world = World::builtin().unwrap();
    let mut hero = traveller();
    hero.zone = Zone::Forest;
    hero.set_life(3, 1);
    let mut loot = world.loot(7).unwrap();
    assert_eq!(
        encounter_rewards(&world, &hero, loot.id),
        (
            loot.id,
            1,
            hero.boosted_xp(rpg::victory_xp(world.tier(7))),
            hero.risk(world.tier(7))
        )
    );
    loot.xp = Some(250);
    loot.risk = Some(2);
    loot.level = Some(2);
    let mut defeat = hero.clone();
    settle(
        &world,
        &mut defeat,
        Outcome::Defeat,
        Some(loot),
        Uuid::now_v7(),
        Some(20),
        true,
    );
    assert_eq!(defeat.current_life(), 1);
    assert_eq!(defeat.rpg.xp, 0);
    let encounter = Uuid::now_v7();
    let mut retry = hero.clone();
    for c in [&mut hero, &mut retry] {
        settle(
            &world,
            c,
            Outcome::Victory,
            Some(loot),
            encounter,
            Some(3),
            false,
        );
        assert_eq!((c.current_life(), c.rpg.recovery), (4, 5));
        assert_eq!((c.rpg.xp, c.level()), (303, 3));
        assert!(c.valid());
    }
    assert_eq!(hero, retry);
    advance(&mut hero, u32::MAX);
    assert_eq!(hero.level(), rpg::MAX_LEVEL);
    assert_eq!(hero.rpg.xp, rpg::xp_for(rpg::MAX_LEVEL));
    assert_eq!(hero.current_life(), 4);
    assert!(hero.valid());
}

#[test]
fn archived_victory_preserves_life_and_never_uses_an_unrecorded_table_value() {
    let world = World::builtin().unwrap();
    let mut hero = traveller();
    hero.zone = Zone::Forest;
    hero.set_life(2, 8);
    let encounter = Uuid::now_v7();
    assert_eq!(
        settle(
            &world,
            &mut hero,
            Outcome::Victory,
            None,
            encounter,
            None,
            false
        ),
        Notice::Victory
    );
    assert_eq!((hero.current_life(), hero.rpg.recovery), (2, 8));
    assert_eq!(hero.gold, 18);
    assert_eq!(hero.rpg.xp, hero.boosted_xp(rpg::victory_xp(0)));
    assert_eq!(hero.victories, 1);
    assert!(hero.drops.is_empty());
}

#[test]
fn dungeon_party_shares_a_kill_but_each_seat_earns_its_own_xp() {
    let world = World::builtin().unwrap();
    let mut boss = world.loot(24).unwrap();
    boss.tier = Some(world.tier(boss.id));
    let encounter = Uuid::now_v7();
    // The Bellkeeper is level 15 and worth 150 base XP. Every guest here
    // has the human tradition. The eliminated guest lost with life left.
    for (level, end, eliminated, preview, paid) in [
        (10, 0, false, 248, 248),
        (15, 5, true, 165, 33),
        (22, 4, false, 21, 21),
        (23, 3, false, 0, 0),
    ] {
        let mut hero = traveller();
        hero.zone = Zone::Dungeon;
        hero.rpg.xp = rpg::xp_for(level);
        let before = hero.rpg.xp;
        let (id, enemy, xp, _) = encounter_rewards(&world, &hero, boss.id);
        assert_eq!((id, enemy, xp), (boss.id, 15, preview));
        let notice = settle(
            &world,
            &mut hero,
            Outcome::Victory,
            Some(boss),
            encounter,
            Some(end),
            eliminated,
        );
        assert_eq!(notice, Notice::Victory);
        assert_eq!(hero.rpg.xp - before, paid);
        assert_eq!(hero.gold, 12 + u32::from(boss.gold));
        assert_eq!(hero.victories, 1);
        assert!(hero.valid());
    }
}

#[test]
fn encounter_preview_and_settlement_respect_remaining_xp_capacity() {
    let world = World::builtin().unwrap();
    let mut hero = traveller();
    hero.zone = Zone::Dungeon;
    hero.rpg.xp = rpg::MAX_XP - 3;
    let boss = Loot {
        level: Some(rpg::MAX_LEVEL),
        tier: Some(2),
        ..world.loot(24).unwrap()
    };
    assert_eq!(rewards(&hero, 2, Some(boss), false).1, 3);
    settle(
        &world,
        &mut hero,
        Outcome::Victory,
        Some(boss),
        Uuid::now_v7(),
        Some(5),
        false,
    );
    assert_eq!(hero.rpg.xp, rpg::MAX_XP);
    assert_eq!(rewards(&hero, 2, Some(boss), false).1, 0);
    assert_eq!(rewards(&hero, 2, Some(boss), true).1, 0);
}

#[test]
fn first_quest_grant_and_xp_are_paid_once_and_only_after_validation() {
    let world = World::builtin().unwrap();
    let first = &world.quests()[0];
    for people in People::PLAYABLE {
        let mut hero = create(
            Appearance {
                people,
                ..Appearance::default()
            },
            0,
            Point::default(),
        )
        .unwrap();
        assert_eq!(hero.gold, 12);
        accept(&mut hero, first).unwrap();
        let mut full = hero.clone();
        full.gold = u32::MAX;
        let unchanged = full.clone();
        assert_eq!(complete(&mut full, first), Err(Notice::Unavailable));
        assert_eq!(full, unchanged);
        complete(&mut hero, first).unwrap();
        assert_eq!(hero.rpg.xp, hero.boosted_xp(rpg::quest_xp()));
        assert_eq!(
            hero.gold,
            12 + u32::from(first.gold) + rpg::first_quest_gold(people)
        );
        assert_eq!(hero.quest_gold(first.gold), u32::from(first.gold));
        let paid = hero.clone();
        assert_eq!(complete(&mut hero, first), Err(Notice::Objective));
        assert_eq!(hero, paid);
    }
}
