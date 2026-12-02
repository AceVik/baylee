//! `cards/sets/2001/src/ody/rites_of_refusal.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "f88e7647-49dc-4d55-99f6-2f153854e5c0"
fn rites_of_refusal() -> CardIndex {
    card_index("f88e7647-49dc-4d55-99f6-2f153854e5c0")
}

/// `Rites of Refusal` ({1}{U}): discards any number of cards and counters
/// target spell unless its controller pays {3} for each card discarded.
#[test]
fn rites_of_refusal_taxes_three_per_discard_and_counters_when_unpaid() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::GRIZZLY_BEARS],
        &[rites_of_refusal(), index::ISLAND, index::FOREST],
    );
    let isl = in_hand(&engine, P1, index::ISLAND).unwrap();
    let f = in_hand(&engine, P1, index::FOREST).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
    let bears = on_stack(&engine, index::GRIZZLY_BEARS).expect("Bears on stack");

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P1, rites_of_refusal());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected discard prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert_eq!((min, max), (0, 2));
    assert!(options.contains(&isl) && options.contains(&f));
    engine
        .apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![isl, f],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayTax { .. },
                ..
            }
        )
    });
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayTax { mana },
        ..
    } = engine.pending().clone()
    else {
        panic!("expected PayTax prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!(mana, 6, "2 discarded cards demand {{6}}");
    engine.apply(P0, PlayerAction::YesNo(false)).unwrap();
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_none());
    assert!(in_graveyard(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, P1, index::ISLAND).is_some());
    assert!(in_graveyard(&engine, P1, index::FOREST).is_some());
}

/// Paying the `{3}` per discarded card lets the targeted spell resolve.
#[test]
fn rites_of_refusal_lets_spell_resolve_when_tax_is_paid() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::GRIZZLY_BEARS],
        &[rites_of_refusal(), index::ISLAND, index::FOREST],
    );
    let isl = in_hand(&engine, P1, index::ISLAND).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
    let bears = on_stack(&engine, index::GRIZZLY_BEARS).expect("Bears on stack");

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P1, rites_of_refusal());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(P1, PlayerAction::ChooseObjects { objects: vec![isl] })
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayTax { .. },
                ..
            }
        )
    });
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayTax { mana },
        ..
    } = engine.pending().clone()
    else {
        panic!("expected PayTax prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!(mana, 3, "1 discarded card demands {{3}}");
    engine.apply(P0, PlayerAction::YesNo(true)).unwrap();
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(lk::pool_total(&engine, P0), 0, "the {{3}} tax was spent");
}
