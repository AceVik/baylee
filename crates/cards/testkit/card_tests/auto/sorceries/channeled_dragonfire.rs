//! Channeled Dragonfire, played from hand and graveyard.

use super::*;
use baylee_core::generated::index;
use baylee_engine::choice::TargetPrompt;
use baylee_engine::object::Status;

#[test]
fn channeled_dragonfire_taps_a_creature_for_five_generic_mana() {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let card = card_index("91179937-6f55-4d1b-8f06-2efe1c8fea7a");
    let mut engine = Duel::new(102, forest())
        .hand(0, &[card])
        .battlefield(0, &[mountain(), mountain(), mountain(), index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    let spell = in_hand(&engine, caster, card).unwrap();
    let creature = on_battlefield(&engine, caster, index::CRAW_WURM).unwrap();
    let aim_at_opponent = |engine: &mut Engine<RegistryLookup>| {
        engine
            .apply(
                caster,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![opponent],
                },
            )
            .unwrap();
    };

    cast_from_hand(&mut engine, caster, card);
    aim_at_opponent(&mut engine);
    pass_until(&mut engine, stack_is_empty);
    assert!(
        engine
            .state()
            .zones
            .contains(spell, ZoneLocation::Graveyard(caster))
    );

    engine
        .apply(caster, PlayerAction::CastSpell { card: spell })
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseTargets { options, min: 0, max: 1, reason: TargetPrompt::Harmonize { generic: 5 }, .. }
            if options.contains(&creature)
    ));
    engine
        .apply(
            caster,
            PlayerAction::ChooseTargets {
                objects: vec![creature],
                players: vec![],
            },
        )
        .unwrap();
    aim_at_opponent(&mut engine);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 16);
    assert!(
        engine
            .state()
            .object(creature)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    assert!(
        engine
            .state()
            .zones
            .contains(spell, ZoneLocation::Exile(caster))
    );
}
