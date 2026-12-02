//! Godo's Irregulars — {R} — Creature — Human Warrior (1/1)
//! "{R}: This creature deals 1 damage to target creature blocking it."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn godo_s_irregulars() -> CardIndex {
    card_index("bcf0ca90-134f-43af-890a-558c5e82974e")
}

#[test]
fn godos_irregulars_deals_1_damage_to_blocking_creature_before_combat_damage() {
    let mut e = lk::game(
        24,
        &[godo_s_irregulars()],
        &[savannah_lions(), grizzly_bears()],
        &[],
        &[],
    );
    let irregulars = lk::obj(&e, lk::P0, godo_s_irregulars());
    let lions = lk::obj(&e, lk::P1, savannah_lions());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    let _ = lk::attack(&mut e, &[irregulars]);
    lk::block(&mut e, &[(lions, irregulars)]);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, lk::P0, godo_s_irregulars(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected blocker target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&lions));
    assert!(!options.contains(&bears));
    lk::aim(&mut e, &[lions], &[]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, savannah_lions()).is_some());
    assert!(on_battlefield(&e, lk::P0, godo_s_irregulars()).is_some());
}
