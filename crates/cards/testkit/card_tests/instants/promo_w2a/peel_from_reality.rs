//! `cards/2005/src/rav/peel_from_reality.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "65dc05d0-f885-4fe5-9a23-d6b75185c179"
fn peel_from_reality() -> CardIndex {
    card_index("65dc05d0-f885-4fe5-9a23-d6b75185c179")
}

/// Peel from Reality ({1}{U}): returns target creature you control and target
/// creature you don't control to their owners' hands, enforcing controller
/// restrictions on each target clause.
#[test]
fn peel_from_reality_bounces_one_yours_and_one_theirs() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[peel_from_reality()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, peel_from_reality());

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected first target prompt, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![bears], "first target must be a creature you control");
    lk::aim(&mut engine, &[bears], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![giant],
        "second target must be a creature you don't control"
    );
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, bears), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, giant), Zone::Hand);
}

/// Negative control: uncastable without a creature you control.
#[test]
fn peel_from_reality_requires_creature_on_both_sides() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[peel_from_reality()],
        &[],
    );
    let peel = in_hand(&engine, P0, peel_from_reality()).expect("Peel in hand");

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal.castable.contains(&peel),
        "cannot cast without a creature you control"
    );
}
