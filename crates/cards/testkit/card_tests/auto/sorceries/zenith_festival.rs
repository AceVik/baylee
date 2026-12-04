//! Zenith Festival, played for its variable Harmonize price.

use super::*;
use baylee_core::generated::index;
use baylee_engine::choice::{NumberPrompt, TargetPrompt};
use baylee_engine::event::Cause;
use baylee_engine::zone::ZonePosition;

#[test]
fn zenith_festival_harmonizes_for_x_and_plays_cards_through_the_next_turn() {
    let caster = PlayerId::new(0);
    let card = card_index("4dabba8c-0490-41ec-a03e-f7d0c9f0edb6");
    let mut engine = Duel::new(41, mountain())
        .hand(0, &[card])
        .battlefield(0, &[mountain(), mountain(), index::CRAW_WURM])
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

    let exiled: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(caster))
        .iter()
        .rev()
        .take(3)
        .copied()
        .collect();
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
    pass_until(&mut engine, stack_is_empty);

    let exile = ZoneLocation::Exile(caster);
    assert!(engine.state().zones.contains(spell, exile));
    for &land in &exiled {
        assert!(engine.state().zones.contains(land, exile));
        assert!(priority_offer(&engine).lands.contains(&land));
    }

    let next_main_phase = |engine: &mut Engine<RegistryLookup>| {
        let last = engine.state().turn.number;
        pass_until(engine, |engine| {
            engine.state().turn.number > last
                && engine.state().turn.active == caster
                && engine.state().turn.phase == Phase::FirstMain
                && matches!(engine.pending(), Pending::Priority { player, .. } if *player == caster)
        });
    };
    next_main_phase(&mut engine);
    engine
        .apply(caster, PlayerAction::PlayLand { card: exiled[0] })
        .unwrap();
    assert!(
        engine
            .state()
            .zones
            .contains(exiled[0], ZoneLocation::Battlefield)
    );

    next_main_phase(&mut engine);
    for &land in &exiled[1..] {
        assert!(engine.state().zones.contains(land, exile));
        assert!(!priority_offer(&engine).lands.contains(&land));
    }
}
