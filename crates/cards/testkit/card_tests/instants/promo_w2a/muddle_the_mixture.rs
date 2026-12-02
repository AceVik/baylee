//! `cards/2005/src/rav/muddle_the_mixture.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "0826cf7d-7ccc-459b-a92f-29dc169628f8"
fn muddle_the_mixture() -> CardIndex {
    card_index("0826cf7d-7ccc-459b-a92f-29dc169628f8")
}

/// Muddle the Mixture ({U}{U}): counters target instant or sorcery spell, and
/// cannot legally target a creature spell on the stack.
#[test]
fn muddle_the_mixture_counters_instant_and_rejects_creature_spell() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[muddle_the_mixture()],
        &[index::GRIZZLY_BEARS, index::SHOCK],
    );
    let muddle = in_hand(&engine, P0, muddle_the_mixture()).expect("Muddle in hand");

    // Advance to P1's main phase; P1 casts creature spell Grizzly Bears -> cannot counter.
    reach_their_main_phase(&mut engine, P1);
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P1, index::GRIZZLY_BEARS);
    engine.apply(P1, PlayerAction::PassPriority).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected P0 priority, got {:?}", engine.pending());
    };
    assert!(
        !legal.castable.contains(&muddle),
        "creature spell is not an instant or sorcery"
    );
    lk::settle(&mut engine);

    // P1 casts Shock targeting P0 -> Muddle the Mixture counters it.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_spell = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    engine.apply(P1, PlayerAction::PassPriority).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P0, muddle_the_mixture(), &[shock_spell], &[]);

    assert_eq!(lk::life(&engine, P0), 20, "Shock was countered");
    assert_eq!(lk::zone_of(&engine, shock_spell), Zone::Graveyard);
}

/// Transmute {1}{U}{U}: discards Muddle the Mixture (MV 2) and searches only
/// for cards with mana value 2.
#[test]
fn muddle_the_mixture_transmutes_for_mv_2_card() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[muddle_the_mixture(), index::GRIZZLY_BEARS, index::SOL_RING],
        &[],
    );
    let muddle = in_hand(&engine, P0, muddle_the_mixture()).expect("Muddle in hand");
    let mv2 = hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);
    let mv1 = hand_to_library_top(&mut engine, P0, index::SOL_RING);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    activate_transmute(&mut engine, P0, muddle);
    assert_eq!(lk::zone_of(&engine, muddle), Zone::Graveyard);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&mv2), "MV 2 matches Muddle the Mixture");
    assert!(!options.contains(&mv1), "MV 1 excluded");
    choose_objects(&mut engine, &[mv2]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, mv2), Zone::Hand);
}
