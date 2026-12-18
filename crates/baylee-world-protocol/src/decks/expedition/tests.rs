use super::*;
use crate::{
    Appearance, People,
    rpg::{TalentEdit, xp_for},
};
use std::collections::BTreeSet;
use uuid::Uuid;

fn hero(level: u8) -> Character {
    let mut hero: Character = serde_json::from_value(serde_json::json!({
        "id": Uuid::now_v7(), "revision": 1, "appearance": Appearance::default(),
        "starter": 0, "zone": "Town", "at": { "x": 0, "z": 0 },
        "gold": 12, "inventory": ["SunSeal", "Eclipse"], "equipped": [],
        "completed": [], "active": null, "won": false, "earned": false, "victories": 0
    }))
    .unwrap();
    hero.rpg.xp = xp_for(level);
    hero
}

fn legal(counts: &[u8], slot: u8, permit: Permit) -> bool {
    valid(counts, slot, permit, false, 0, &[])
}

#[test]
fn original_indices_and_monocolor_identity_are_stable() {
    assert_eq!(CARDS[..LEGACY], super::super::CARDS);
    assert_eq!(
        CARDS.into_iter().collect::<BTreeSet<_>>().len(),
        CARDS.len()
    );
    for (i, name) in CARDS.iter().enumerate() {
        let identities = (0..3).filter(|&slot| in_identity(slot, i)).count();
        assert_eq!(identities, if i == COLORLESS { 3 } else { 1 }, "{name}");
    }
    assert!(!in_identity(3, COLORLESS));
    assert!(!in_identity(0, usize::MAX));
}

#[test]
fn each_stage_has_a_playable_singleton_stock_list_without_rewards() {
    for (stage, total) in SIZES.into_iter().enumerate() {
        let first = LEVELS[stage];
        let hero = hero(first);
        assert_eq!(max_size(first), total);
        assert_eq!(min_level(total), Some(first));
        for block in owned(&hero)[LEGACY..].as_chunks::<BLOCK>().0 {
            let (available, locked) = block.split_at(UNLOCKS[stage]);
            assert!(available.iter().all(|&count| count == 1));
            assert!(locked.iter().all(|&count| count == 0));
        }
        for slot in 0..3 {
            let list = starter(slot, total).unwrap();
            let permit = Permit::for_hero(&hero);
            assert_eq!(permit.extras, 0);
            assert!(legal(&list, slot, permit));
            assert_eq!(size(&list), Some(total));
            assert_eq!(list[usize::from(commander(slot).unwrap())], 1);
            assert_eq!(used(&list, slot), 0);
            assert_eq!(
                list[usize::from(basic(slot).unwrap())] + u8::from(slot != 1),
                total * 2 / 5
            );
            assert!(!legal(&list, slot, Permit::strongest(first - 1)));
            assert!(legal(&list, slot, Permit::strongest(MAX_LEVEL)));
            let ceilings = playable(&hero, slot, total);
            assert!(list.iter().zip(ceilings).all(|(&n, maximum)| n <= maximum));
            assert_eq!(ceilings[COLORLESS], 1);
        }
    }
}

#[test]
fn unlocks_depend_on_both_selected_size_and_level() {
    let veteran = hero(MAX_LEVEL);
    for slot in 0..3 {
        let land = usize::from(basic(slot).unwrap());
        for (stage, total) in SIZES[..3].iter().copied().enumerate() {
            let locked = LEGACY + usize::from(slot) * BLOCK + UNLOCKS[stage];
            assert_eq!(owned(&veteran)[locked], 1);
            assert_eq!(playable(&veteran, slot, total)[locked], 0);
            assert_eq!(playable(&veteran, slot, SIZES[stage + 1])[locked], 1);
            let mut list = starter(slot, total).unwrap();
            list[land] -= 1;
            list[locked] = 1;
            assert!(!legal(&list, slot, Permit::strongest(MAX_LEVEL)));
        }
    }
}

#[test]
fn leader_identity_bans_and_restrictions_always_apply() {
    let permit = Permit::strongest(50);
    for slot in 0..3 {
        let stock = starter(slot, 100).unwrap();
        let land = usize::from(basic(slot).unwrap());
        let leader = usize::from(commander(slot).unwrap());
        let mut missing = stock;
        missing[leader] = 0;
        missing[land] += 1;
        assert!(!legal(&missing, slot, permit));
        for index in [
            leader,
            usize::from(commander((slot + 1) % 3).unwrap()),
            usize::from(basic((slot + 1) % 3).unwrap()),
            usize::from(RESTRICTED[usize::from(slot)]),
            usize::from(BANNED[0]),
            LEGACY + usize::from(slot) * BLOCK,
        ] {
            let mut illegal = stock;
            illegal[land] -= 1;
            illegal[index] += 1;
            assert!(!legal(&illegal, slot, permit), "{}", CARDS[index]);
        }
        let mut basic_only = [0; CARDS.len()];
        basic_only[leader] = 1;
        basic_only[land] = 99;
        assert!(legal(&basic_only, slot, permit));
    }
}

#[test]
fn a_shared_budget_does_not_grant_missing_copies() {
    let permit = Permit::strongest(25);
    let mut list = starter(0, 80).unwrap();
    let two_available = 12;
    assert_eq!(super::super::collection(false, 0)[two_available], 2);
    list[0] -= 2;
    list[two_available] = 3;
    assert_eq!(used(&list, 0), 2);
    assert!(!legal(&list, 0, permit));
    let mut extras = [0; LEGACY];
    extras[two_available] = 1;
    assert!(valid(&list, 0, permit, false, 0, &extras));
    list[0] -= 1;
    list[2] += 1;
    assert_eq!(used(&list, 0), 3);
    assert!(!valid(&list, 0, permit, false, 0, &extras));
    list[two_available] -= 1;
    list[0] += 1;
    assert!(legal(&list, 0, permit));
    assert!(!legal(
        &list,
        0,
        Permit {
            level: 25,
            extras: 1,
            triples: false
        }
    ));
}

#[test]
fn two_points_allow_two_doubles_but_only_large_decks_can_triple() {
    let permit = Permit::strongest(MAX_LEVEL);
    for total in SIZES {
        let mut list = starter(0, total).unwrap();
        list[0] -= 1;
        list[2] += 1;
        assert_eq!(legal(&list, 0, permit), total >= 60);
        list[0] -= 1;
        list[3] += 1;
        assert_eq!(legal(&list, 0, permit), total >= 60);
        list[3] -= 1;
        list[2] += 1;
        assert_eq!(legal(&list, 0, permit), total >= 80);
    }
}

#[test]
fn talent_and_worn_ring_each_supply_one_point_with_size_gates() {
    let mut hero = hero(25);
    assert_eq!(Permit::for_hero(&hero).extras, 0);
    for item in [Item::SunSeal, Item::Eclipse] {
        hero.equipped = vec![item];
        assert_eq!(Permit::for_hero(&hero).extras, 1);
    }
    for talent in [Talent::Foresight, Talent::Echo] {
        assert!(
            hero.rpg
                .talents
                .edit(TalentEdit::Learn(talent), 25, People::Human, 0)
        );
    }
    assert_eq!(Permit::for_hero(&hero), Permit::strongest(25));
    assert_eq!(playable(&hero, 0, 40)[2], 1);
    assert_eq!(playable(&hero, 0, 60)[2], 2);
    assert_eq!(playable(&hero, 0, 80)[2], 3);
    let mut list = starter(0, 80).unwrap();
    list[0] -= 2;
    list[2] += 2;
    assert!(legal(&list, 0, Permit::for_hero(&hero)));
    hero.decks[0] = list.to_vec();
    hero.rpg.xp = xp_for(40);
    let grown = expand(&hero, 0, 100).unwrap();
    assert_eq!(grown[2], 3);
    assert_eq!(used(&grown, 0), 2);
    hero.equipped.clear();
    assert!(expand(&hero, 0, 100).is_none());
    assert_eq!(Permit::for_hero(&hero).extras, 1);
    assert!(!legal(&list, 0, Permit::for_hero(&hero)));
    assert!(legal(&list, 0, Permit::strongest(hero.level())));
    hero.equipped.push(Item::SunSeal);
    hero.rpg.xp = xp_for(10);
    assert_eq!(Permit::for_hero(&hero), Permit::strongest(10));
    assert!(!Permit::for_hero(&hero).triples);
    assert_eq!(playable(&hero, 0, 80), [0; CARDS.len()]);
}

#[test]
fn expansion_preserves_all_edits_even_across_multiple_stages() {
    let mut hero = hero(MAX_LEVEL);
    for slot in 0..3 {
        let list = starter(slot, 40).unwrap();
        hero.decks[usize::from(slot)] = list.to_vec();
        assert_eq!(expand(&hero, slot, 100), starter(slot, 100));
        let basic = usize::from(basic(slot).unwrap());
        let mut custom = list;
        custom[COLORLESS] = 0;
        custom[basic] += 1;
        hero.decks[usize::from(slot)] = custom.to_vec();
        let grown = expand(&hero, slot, 80).unwrap();
        assert_eq!(size(&grown), Some(80));
        assert_eq!(grown[COLORLESS], 0);
        assert!(custom.iter().zip(grown).all(|(&n, count)| count >= n));
        assert_eq!(hero.decks[usize::from(slot)], custom);
        assert!(expand(&hero, slot, 40).is_none());
    }
    hero.rpg.xp = xp_for(9);
    assert!(expand(&hero, 0, 60).is_none());
    hero.rpg.xp = xp_for(50);
    hero.decks[0] = super::super::starter(0, false).unwrap().to_vec();
    assert!(expand(&hero, 0, 80).is_none());
    assert!(expand(&hero, u8::MAX, 80).is_none());
}

#[test]
fn malformed_inputs_and_impossible_permits_fail_closed() {
    let list = starter(0, 40).unwrap();
    let permit = Permit::strongest(MAX_LEVEL);
    for (level, extras, triples) in [
        (0, 0, false),
        (9, 1, false),
        (10, 2, true),
        (50, 2, false),
        (25, 1, true),
        (50, 3, true),
        (51, 2, true),
    ] {
        assert!(!legal(
            &list,
            0,
            Permit {
                level,
                extras,
                triples
            }
        ));
    }
    assert!(!legal(&[], 0, permit));
    assert!(!legal(&list[..LEGACY], 0, permit));
    assert!(!legal(&[u8::MAX; CARDS.len()], 0, permit));
    assert!(!legal(&list, u8::MAX, permit));
    assert!(!valid(&list, 0, permit, true, 3, &[0; CARDS.len()]));
    assert!(!valid(&list, 0, permit, false, 0, &[100; LEGACY]));
    assert!(starter(3, 40).is_none() && starter(0, 41).is_none());
}
