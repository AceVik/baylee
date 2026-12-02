//! `cards/instants/promo_w2b/momentary_blink.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn momentary_blink() -> CardIndex {
    card_index("a3ec6b5d-08ec-4ae0-b1db-c4b87a1849c7")
}

#[test]
fn momentary_blink_returns_own_or_stolen_creature_under_owners_control_with_flashback() {
    let word_of_seizing = card_index("b80d2841-03b0-42d3-ac9b-51e793b1dc24");
    let index_turtle = baylee_core::generated::index::HORNED_TURTLE;
    let mut engine = lk::game(
        SEED,
        &[index_turtle],
        &[llanowar_elves()],
        &[momentary_blink(), shock(), word_of_seizing],
        &[],
    );
    let turtle = lk::obj(&engine, lk::P0, index_turtle);
    let old_turtle_ver = engine.state().object(turtle).unwrap().version;
    let their_elves = lk::obj(&engine, lk::P1, llanowar_elves());
    let blink_id = in_hand(&engine, lk::P0, momentary_blink()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, lk::P0, shock(), &[turtle], &[]);
    assert_eq!(lk::damage_on(&engine, turtle), 2);

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, lk::P0, momentary_blink());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected creature you control target choice");
    };
    assert!(options.contains(&turtle));
    assert!(!options.contains(&their_elves));
    lk::aim(&mut engine, &[turtle], &[]);
    lk::settle(&mut engine);

    let new_turtle = on_battlefield(&engine, lk::P0, index_turtle).unwrap();
    assert_ne!(
        engine.state().object(new_turtle).unwrap().version,
        old_turtle_ver,
        "exiled and returned as a new object"
    );
    assert_eq!(lk::damage_on(&engine, new_turtle), 0);
    assert_eq!(kit::zone_of(&engine, blink_id), Zone::Graveyard);

    // Gain control of P1's Llanowar Elves with Word of Seizing, then Flashback Momentary Blink:
    // "return it under its owner's control" puts it back under P1's control, and exiles Blink.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 5)]);
    lk::cast_at(&mut engine, lk::P0, word_of_seizing, &[their_elves], &[]);
    assert_eq!(kit::controller_of(&engine, their_elves), lk::P0);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 4)]);
    engine
        .apply(lk::P0, PlayerAction::CastSpell { card: blink_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    lk::aim(&mut engine, &[their_elves], &[]);
    lk::settle(&mut engine);

    let returned_elves = on_battlefield(&engine, lk::P1, llanowar_elves()).unwrap();
    assert_eq!(kit::controller_of(&engine, returned_elves), lk::P1);
    assert_eq!(kit::zone_of(&engine, blink_id), Zone::Exile);
}
