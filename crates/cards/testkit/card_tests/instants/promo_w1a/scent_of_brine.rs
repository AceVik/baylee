//! `cards/sets/1999/src/uds/scent_of_brine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "c22b5968-adea-4f74-877d-8ac2ee452769"
fn scent_of_brine() -> CardIndex {
    card_index("c22b5968-adea-4f74-877d-8ac2ee452769")
}

/// `Scent of Brine` ({1}{U}): offers only blue cards in hand to reveal and
/// counters target spell unless its controller pays {1} per card revealed.
#[test]
fn scent_of_brine_reveals_only_blue_cards_and_counters_when_unpaid() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::GRIZZLY_BEARS],
        &[
            scent_of_brine(),
            counterspell(),
            opt(),
            lightning_bolt(),
            index::ISLAND,
        ],
    );
    let cs = in_hand(&engine, P1, counterspell()).unwrap();
    let opt_card = in_hand(&engine, P1, opt()).unwrap();
    let bolt = in_hand(&engine, P1, lightning_bolt()).unwrap();
    let isl = in_hand(&engine, P1, index::ISLAND).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
    let bears = on_stack(&engine, index::GRIZZLY_BEARS).expect("Bears on stack");

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P1, scent_of_brine());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected reveal prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert_eq!(min, 0);
    assert!(options.contains(&cs) && options.contains(&opt_card));
    assert!(
        !options.contains(&bolt) && !options.contains(&isl),
        "only blue cards may be revealed: {options:?}"
    );
    engine
        .apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![cs, opt_card],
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
    assert_eq!(mana, 2, "2 revealed blue cards demand {{2}}");
    engine.apply(P0, PlayerAction::YesNo(false)).unwrap();
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_none());
    assert!(
        in_hand(&engine, P1, counterspell()).is_some() && in_hand(&engine, P1, opt()).is_some(),
        "revealed cards stay in hand"
    );
}

/// Paying `{1}` for each revealed blue card lets the targeted spell resolve.
#[test]
fn scent_of_brine_lets_spell_resolve_when_tax_is_paid() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::GRIZZLY_BEARS],
        &[scent_of_brine(), counterspell(), opt()],
    );
    let cs = in_hand(&engine, P1, counterspell()).unwrap();
    let opt_card = in_hand(&engine, P1, opt()).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
    let bears = on_stack(&engine, index::GRIZZLY_BEARS).expect("Bears on stack");

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P1, scent_of_brine());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![cs, opt_card],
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
    assert_eq!(mana, 2);
    engine.apply(P0, PlayerAction::YesNo(true)).unwrap();
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(lk::pool_total(&engine, P0), 0);
}
