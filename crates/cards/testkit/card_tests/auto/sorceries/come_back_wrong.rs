//! `Come Back Wrong` — destroy target creature, reanimate under your control,
//! sacrifice at your next end step (and CR 111.8: tokens are not returned).

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

#[test]
fn come_back_wrong_steals_destroyed_creature_and_sacrifices_at_your_next_end_step() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(901, forest())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[index::COME_BACK_WRONG])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0));

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).expect("p1's Bears on battlefield");
    for source in all_on_battlefield(&engine, p0, swamp()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let spell = in_hand(&engine, p0, index::COME_BACK_WRONG).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&bears));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Grizzly Bears was destroyed and returned under P0's control!
    let stolen = on_battlefield(&engine, p0, index::GRIZZLY_BEARS)
        .expect("destroyed creature card must return under P0's control");
    assert_eq!(engine.state().object(stolen).unwrap().controller, p0);
    assert_eq!(engine.state().object(stolen).unwrap().owner, p1);

    // Advance to P0's end step and let the delayed sacrifice trigger resolve.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1 && e.state().turn.step == Step::Main
    });

    assert!(
        on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_none()
            && on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none(),
        "stolen creature must be sacrificed at the beginning of P0's next end step",
    );
    let in_p1_gy = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(p1))
        .iter()
        .any(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == index::GRIZZLY_BEARS))
        });
    assert!(in_p1_gy, "sacrificed Bears must end up in owner P1's graveyard");
}

#[test]
fn come_back_wrong_does_not_steal_indestructible_or_token_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(902, forest())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .battlefield(1, &[index::TAJIC_BLADE_OF_THE_LEGION])
        .hand(0, &[index::COME_BACK_WRONG])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0));

    let tajic = on_battlefield(&engine, p1, index::TAJIC_BLADE_OF_THE_LEGION).unwrap();
    for source in all_on_battlefield(&engine, p0, swamp()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let spell = in_hand(&engine, p0, index::COME_BACK_WRONG).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![tajic],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Indestructible creature was not destroyed, so it stays under P1's control.
    assert_eq!(
        on_battlefield(&engine, p1, index::TAJIC_BLADE_OF_THE_LEGION),
        Some(tajic),
        "indestructible creature must stay under P1's control",
    );
    assert!(engine.state().delayed.is_empty());

    // CR 111.8: destroying a creature token does not return it or register a delayed trigger.
    let mut tok_engine = Duel::new(903, forest())
        .battlefield(0, &[swamp(), swamp(), swamp(), plains(), plains()])
        .hand(0, &[index::RAISE_THE_ALARM, index::COME_BACK_WRONG])
        .start();
    keep_mulligans(&mut tok_engine);
    assert!(walk_to_own_main(&mut tok_engine, p0));

    for source in all_on_battlefield(&tok_engine, p0, plains()) {
        tok_engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let alarm = in_hand(&tok_engine, p0, index::RAISE_THE_ALARM).unwrap();
    tok_engine
        .apply(p0, PlayerAction::CastSpell { card: alarm })
        .unwrap();
    pass_until(&mut tok_engine, stack_is_empty);

    let soldier_token = tok_engine
        .state()
        .battlefield_seen()
        .find(|&id| tok_engine.state().object(id).is_some_and(|o| o.token.is_some()))
        .expect("Raise the Alarm created Soldier tokens");

    for source in all_on_battlefield(&tok_engine, p0, swamp()) {
        tok_engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let cbw = in_hand(&tok_engine, p0, index::COME_BACK_WRONG).unwrap();
    tok_engine
        .apply(p0, PlayerAction::CastSpell { card: cbw })
        .unwrap();
    tok_engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![soldier_token],
            },
        )
        .unwrap();
    pass_until(&mut tok_engine, stack_is_empty);

    let remaining_tokens = tok_engine
        .state()
        .battlefield_seen()
        .filter(|&id| tok_engine.state().object(id).is_some_and(|o| o.token.is_some()))
        .count();
    assert_eq!(remaining_tokens, 1, "destroyed token must not return (CR 111.8)");
    assert!(
        tok_engine.state().delayed.is_empty(),
        "no delayed sacrifice trigger should be registered for a destroyed token",
    );
}
