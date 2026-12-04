//! Cast the creature, then cast its prepared sorcery from exile.

use super::*;
use baylee_engine::choice::PREPARED_CAST;

#[test]
fn prepared_raise_dead_returns_only_a_creature_from_its_controllers_graveyard() {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let card = card_index("fd01229f-1c4c-4ad1-bc6f-4023f24d8c71");
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 5])
        .hand(0, &[card, quiet_creature(), lightning_bolt()])
        .hand(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    hand_to_graveyard(&mut engine, opponent, llanowar_elves());
    hand_to_graveyard(&mut engine, caster, lightning_bolt());
    cast_from_hand(&mut engine, caster, card);
    pass_until(&mut engine, |e| at_rest(e, caster));

    let creature = on_battlefield(&engine, caster, card).unwrap();
    let copy = engine
        .state()
        .prepared_copy(creature)
        .expect("enters prepared");
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("caster has priority after the creature resolves");
    };
    assert_eq!(engine.state().players[0].mana_pool.total(), 1);
    assert!(!legal.castable.contains(&copy));
    assert!(!legal.abilities.contains(&(creature, PREPARED_CAST)));

    let target = hand_to_graveyard(&mut engine, caster, quiet_creature());
    engine
        .apply(caster, PlayerAction::CastSpell { card: copy })
        .unwrap();
    assert!(matches!(engine.pending(), Pending::ChooseTargets { .. }));
    engine.apply(caster, PlayerAction::CancelCast).unwrap();
    assert_eq!(engine.state().prepared_copy(creature), Some(copy));
    assert_eq!(engine.state().players[0].mana_pool.total(), 1);

    engine
        .apply(
            caster,
            PlayerAction::ActivateAbility {
                source: creature,
                ability_index: PREPARED_CAST,
            },
        )
        .unwrap();
    assert_eq!(aim_at(&mut engine, caster, target), vec![target]);
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
    assert!(engine.state().prepared_copy(creature).is_none());
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(in_hand(&engine, caster, quiet_creature()), Some(target));
    assert!(engine.state().object(copy).is_none());
}
