//! `crates/cards/sets/2005/src/rav/drooling_groodion.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn drooling_groodion() -> CardIndex {
    card_index("b027a80b-30cf-4e7b-8902-efd584e0edf7")
}

/// Drooling Groodion ({3}{B}{B}{G} 4/3 Beast):
/// "{2}{B}{G}, Sacrifice a creature: Target creature gets +2/+2 until end of
/// turn. Another target creature gets -2/-2 until end of turn."
#[test]
fn drooling_groodion_pumps_one_creature_and_shrinks_a_distinct_creature() {
    let mut e = lk::game(
        SEED,
        &[drooling_groodion(), index::HILL_GIANT, index::LANTERN_KAMI],
        &[index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let kami = lk::obj(&e, lk::P0, index::LANTERN_KAMI);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Black, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    activate(&mut e, lk::P0, drooling_groodion(), 0);

    // First target: creature getting +2/+2.
    lk::aim(&mut e, &[giant], &[]);

    // Second target: ANOTHER creature getting -2/-2 (must exclude Hill Giant).
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected second target choice, got {:?}", e.pending());
    };
    assert!(
        !options.contains(&giant),
        "second target must be distinct from the first"
    );
    assert!(options.contains(&bears));
    lk::aim(&mut e, &[bears], &[]);

    // Cost: sacrifice a creature you control.
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected sacrifice choice, got {:?}", e.pending());
    };
    assert!(options.contains(&kami));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![kami],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
    assert_eq!(pt(&e, giant), (5, 5), "first target got +2/+2");
    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Graveyard,
        "2/2 Bears died to -2/-2"
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, giant), (3, 3), "pump wears off at end of turn");
}
