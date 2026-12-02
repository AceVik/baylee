//! `cards/sorceries/promo_w3/ideas_unbound.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::subtypes;

// oracle_id = "6b4d34bc-fa64-4c42-90e0-190671a5b988"
fn ideas_unbound() -> CardIndex {
    card_index("6b4d34bc-fa64-4c42-90e0-190671a5b988")
}

/// `Ideas Unbound` (`{U}{U}`, Sorcery — Arcane): draws three cards immediately,
/// then discards three cards once at the beginning of the next end step.
#[test]
fn ideas_unbound_draws_three_and_discards_three_at_next_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island()])
        .hand(0, &[ideas_unbound(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, ideas_unbound()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Ideas Unbound has the Arcane subtype"
    );

    cast_from_hand(&mut engine, p0, ideas_unbound());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        4,
        "1 remaining card + 3 drawn = 4 cards in hand"
    );

    // Advance to end step: delayed trigger forces discarding 3 cards.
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
        panic!(
            "expected end-step discard prompt for Ideas Unbound, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max), (p0, 3, 3));
    assert_eq!(options.len(), 4);

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: options[..3].to_vec(),
            },
        )
        .unwrap();
    reach_their_main_phase(&mut engine, p1);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        1,
        "3 of 4 cards discarded at end step"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        4,
        "Ideas Unbound plus 3 discarded cards in graveyard"
    );

    // Delayed trigger does not recur on subsequent end steps.
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        2,
        "1 kept card + 1 turn-3 draw step card (no second discard)"
    );
}
