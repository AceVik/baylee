//! `crates/cards/sets/2000/src/pcy/rhystic_scrying.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rhystic_scrying() -> CardIndex {
    card_index("7a07971a-bfc3-4d36-ad8a-b9d395cbd6e9")
}

/// Rhystic Scrying ({2}{U}{U}) draws three cards first; when no player pays
/// {2}, the caster keeps all three cards.
#[test]
fn rhystic_scrying_keeps_all_three_drawn_cards_when_nobody_pays() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4030, forest())
        .battlefield(0, &[island(); 4])
        .hand(0, &[rhystic_scrying()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, rhystic_scrying());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        3,
        "caster has already drawn three cards before the {{2}} payment question"
    );

    for seat in [p0, p1] {
        let Pending::YesNo {
            player,
            prompt: YesNoPrompt::PayMana { cost },
            ..
        } = engine.pending().clone()
        else {
            panic!(
                "expected PayMana prompt for {seat:?}, got {:?}",
                engine.pending()
            );
        };
        assert_eq!(player, seat);
        assert_eq!(cost, baylee_core::mana::ManaCost::parse("{2}"));
        engine.apply(seat, PlayerAction::YesNo(false)).unwrap();
    }

    pass_until(&mut engine, |e| at_rest(e, p0));
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 3);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        1
    );
    assert!(in_graveyard(&engine, p0, rhystic_scrying()).is_some());
}

/// When an opponent pays {2} (tapping lands inside the CR 605.3a payment
/// window), the caster must discard three cards.
#[test]
fn rhystic_scrying_forces_caster_to_discard_three_when_opponent_pays_two() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4031, forest())
        .battlefield(0, &[island(); 4])
        .battlefield(1, &[plains(), plains()])
        .hand(0, &[rhystic_scrying(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, rhystic_scrying());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });

    // Active player declines; opponent agrees and taps two Plains in the payment window.
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    let Pending::YesNo { player, .. } = engine.pending().clone() else {
        panic!("expected P1 PayMana prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, p1);
    engine.apply(p1, PlayerAction::YesNo(true)).unwrap();

    tap_all_mana(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P0 discard choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (3, 3));
    assert_eq!(options.len(), 4, "1 starting card + 3 drawn = 4 in hand");
    let to_discard = options[..3].to_vec();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: to_discard,
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        4,
        "three discarded cards plus Rhystic Scrying"
    );
    assert_eq!(
        engine.state().players[1].mana_pool.total(),
        0,
        "opponent spent the {{2}} paid"
    );
    assert!(in_graveyard(&engine, p0, rhystic_scrying()).is_some());
}
