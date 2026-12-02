//! `crates/cards/sets/2006/src/gpt/mourning_thrull.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn mourning_thrull() -> CardIndex {
    card_index("0406a534-c69c-40bb-801f-228a662ac1a2")
}

/// Mourning Thrull ({1}{W/B} 1/1 Thrull):
/// "Flying."
/// "Whenever this creature deals damage, you gain that much life."
#[test]
fn mourning_thrull_flies_and_gains_life_equal_to_damage_dealt() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[mourning_thrull(), index::HOLY_STRENGTH],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Hybrid {1}{W/B} paid with {1}{B}, then enchanted with Holy Strength -> 2/3 Flying.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Black, 1),
            (ManaColor::White, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, mourning_thrull(), &[], &[]);
    let thrull = lk::obj(&e, lk::P0, mourning_thrull());
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[thrull], &[]);
    assert_eq!(pt(&e, thrull), (2, 3));

    // Next turn: flies over Grizzly Bears, deals 2 damage, and gains 2 life.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[thrull]);
    assert!(!lk::may_block(&offer, bears, thrull));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
    assert_eq!(
        lk::life(&e, lk::P0),
        22,
        "gained life equal to 2 damage dealt"
    );
}
