//! Sewerdreg — {3}{B}{B} — Creature — Spirit (3/3)
//! "Swampwalk; Sacrifice this creature: Exile target card from a graveyard."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sewerdreg() -> CardIndex {
    card_index("f05e3fb4-a7e0-4dfa-9f3e-5109be79ef16")
}

#[test]
fn sewerdreg_has_swampwalk_and_sacrifices_to_exile_target_graveyard_card() {
    let mut e = lk::game(
        37,
        &[sewerdreg()],
        &[swamp(), grizzly_bears()],
        &[],
        &[island()],
    );
    let dreg = lk::obj(&e, lk::P0, sewerdreg());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let gy_isl = hand_to_graveyard(&mut e, lk::P1, island());

    let blocks = lk::attack(&mut e, &[dreg]);
    assert!(!lk::may_block(&blocks, bears, dreg));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    lk::use_ability(&mut e, lk::P0, sewerdreg(), 0, &[gy_isl], &[]);
    assert!(in_graveyard(&e, lk::P0, sewerdreg()).is_some());
    assert_eq!(lk::zone_of(&e, gy_isl), Zone::Exile);
}
