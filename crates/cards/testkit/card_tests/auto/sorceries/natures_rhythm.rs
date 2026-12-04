//! Nature's Rhythm, played for its variable Harmonize price.

use super::*;
use baylee_core::generated::index;
use baylee_engine::choice::{NumberPrompt, TargetPrompt};
use baylee_engine::event::Cause;
use baylee_engine::zone::ZonePosition;

#[test]
fn natures_rhythm_harmonizes_with_x_and_four_green_mana() {
    let caster = PlayerId::new(0);
    let card = card_index("0259f063-3e3f-4e07-9066-f748d4819829");
    let mut engine = Duel::new(150, index::CENTAUR_COURSER)
        .hand(0, &[card])
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), index::CRAW_WURM],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    let spell = in_hand(&engine, caster, card).unwrap();
    let creature = on_battlefield(&engine, caster, index::CRAW_WURM).unwrap();
    engine
        .dev_state_mut(caster)
        .unwrap()
        .move_object(
            spell,
            ZoneLocation::Graveyard(caster),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    engine.sync_static_effects_for_tests();
    engine.refresh_offer();
    tap_all_mana(&mut engine, caster);

    engine
        .apply(caster, PlayerAction::CastSpell { card: spell })
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseNumber { reason: NumberPrompt::X, max, .. } if *max >= 3
    ));
    engine.apply(caster, PlayerAction::ChooseNumber(3)).unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseTargets {
            reason: TargetPrompt::Harmonize { generic: 3 },
            ..
        }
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
    assert_eq!(engine.state().object(spell).unwrap().x_value, 3);

    pass_until(&mut engine, |engine| {
        matches!(
            engine.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending() else {
        unreachable!();
    };
    let found = options[0];
    engine
        .apply(
            caster,
            PlayerAction::ChooseObjects {
                objects: vec![found],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        engine
            .state()
            .zones
            .contains(found, ZoneLocation::Battlefield)
    );
    assert!(
        engine
            .state()
            .zones
            .contains(spell, ZoneLocation::Exile(caster))
    );
}
