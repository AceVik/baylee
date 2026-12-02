//! `cards/instants/mv_1/wing_puncture.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "5de32ec7-3085-4b6b-a52e-5a1b3fdf07d3"
fn wing_puncture() -> CardIndex {
    card_index("5de32ec7-3085-4b6b-a52e-5a1b3fdf07d3")
}

/// Wing Puncture (`{G}`): target creature you control deals damage equal to its
/// power to target creature with flying (excluding non-flyers and opponent's
/// creatures from their respective target slots).
#[test]
fn wing_puncture_has_your_creature_bite_target_flyer_for_its_power() {
    let mut engine = lk::game(
        SEED,
        &[index::CRAW_WURM],
        &[index::SERRA_ANGEL, index::HILL_GIANT],
        &[wing_puncture()],
        &[],
    );
    let wurm = lk::obj(&engine, P0, index::CRAW_WURM);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut engine, P0, wing_puncture());

    // First target: creature you control.
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected first target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![wurm],
        "first target must be controlled by you"
    );
    lk::aim(&mut engine, &[wurm], &[]);

    // Second target: creature with flying.
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![angel],
        "second target must have flying (excludes non-flying {giant:?})"
    );
    lk::aim(&mut engine, &[angel], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, angel), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, wurm), Zone::Battlefield);
    assert_eq!(lk::damage_on(&engine, wurm), 0, "bite is one-way damage");
}
