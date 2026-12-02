//! `cards/sets/2000/src/pcy/withdraw.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "626882c5-15a8-43ea-ab08-33a7e949c88c"
fn withdraw() -> CardIndex {
    card_index("626882c5-15a8-43ea-ab08-33a7e949c88c")
}

/// `Withdraw` ({U}{U}): bounces target creature, then bounces a second distinct
/// target creature unless its controller pays {1}.
#[test]
fn withdraw_bounces_both_distinct_creatures_when_tax_is_declined() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[withdraw()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, withdraw());
    lk::aim(&mut engine, &[bears], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected second creature target prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(
        options,
        vec![giant],
        "first target is excluded from 'another target creature'"
    );
    lk::aim(&mut engine, &[giant], &[]);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayTax { .. },
                ..
            }
        )
    });
    assert!(
        in_hand(&engine, P1, index::GRIZZLY_BEARS).is_some(),
        "first creature returned before the second's payment choice"
    );
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayTax { mana },
        ..
    } = engine.pending().clone()
    else {
        panic!("expected PayTax prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert_eq!(mana, 1);
    engine.apply(P1, PlayerAction::YesNo(false)).unwrap();
    lk::settle(&mut engine);

    assert!(in_hand(&engine, P1, index::GRIZZLY_BEARS).is_some());
    assert!(in_hand(&engine, P1, index::HILL_GIANT).is_some());
}

/// Paying `{1}` keeps the second creature on the battlefield while the first
/// creature is still returned to its owner's hand.
#[test]
fn withdraw_keeps_second_creature_when_controller_pays_one() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[withdraw()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P1, &[(ManaColor::Colorless, 1)]);
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, withdraw());
    lk::aim(&mut engine, &[bears], &[]);
    lk::aim(&mut engine, &[giant], &[]);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayTax { .. },
                ..
            }
        )
    });
    engine.apply(P1, PlayerAction::YesNo(true)).unwrap();
    lk::settle(&mut engine);

    assert!(in_hand(&engine, P1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, P1, index::HILL_GIANT).is_some());
    assert_eq!(lk::pool_total(&engine, P1), 0, "the {{1}} tax was paid");
}
