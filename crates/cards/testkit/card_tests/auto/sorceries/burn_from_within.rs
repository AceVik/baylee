//! `Burn from Within` — deals X damage to any target; if a creature is dealt
//! damage this way, it loses indestructible until EOT and is exiled if it would
//! die this turn.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

#[test]
fn burn_from_within_strips_indestructible_and_exiles_lethal_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(911, forest())
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(1, &[index::TAJIC_BLADE_OF_THE_LEGION])
        .hand(0, &[index::BURN_FROM_WITHIN])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0));

    let tajic = on_battlefield(&engine, p1, index::TAJIC_BLADE_OF_THE_LEGION).unwrap();
    for source in all_on_battlefield(&engine, p0, mountain()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let spell = in_hand(&engine, p0, index::BURN_FROM_WITHIN).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    let Pending::ChooseNumber { .. } = engine.pending().clone() else {
        panic!("expected X choice, got {:?}", engine.pending());
    };
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    let Pending::ChooseTargets { .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![tajic],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        on_battlefield(&engine, p1, index::TAJIC_BLADE_OF_THE_LEGION).is_none(),
        "Tajic lost indestructible and took lethal damage",
    );
    let in_exile = engine
        .state()
        .zones
        .list(ZoneLocation::Exile(p1))
        .iter()
        .any(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == index::TAJIC_BLADE_OF_THE_LEGION))
        });
    assert!(in_exile, "Tajic must be exiled instead of going to graveyard");
}

#[test]
fn burn_from_within_for_zero_does_not_strip_indestructible_and_can_hit_players() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(912, forest())
        .battlefield(0, &[mountain(); 5])
        .battlefield(1, &[index::TAJIC_BLADE_OF_THE_LEGION])
        .hand(0, &[index::BURN_FROM_WITHIN, index::BURN_FROM_WITHIN])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0));

    let tajic = on_battlefield(&engine, p1, index::TAJIC_BLADE_OF_THE_LEGION).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mountains[0] })
        .unwrap();

    // First Burn from Within with X = 0 targeting Tajic: 0 damage is NOT dealt!
    let first_burn = in_hand(&engine, p0, index::BURN_FROM_WITHIN).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: first_burn })
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![tajic],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .object(tajic)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::INDESTRUCTIBLE),
        "X = 0 dealt no damage so Tajic must keep indestructible",
    );

    // Second Burn from Within with X = 3 targeting opponent P1 directly.
    for &m in &mountains[1..5] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: m })
            .unwrap();
    }
    let second_burn = in_hand(&engine, p0, index::BURN_FROM_WITHIN).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: second_burn })
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 17);
}
