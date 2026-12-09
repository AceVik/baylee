//! Warping Wurm's phase-in trigger follows its original permanent.

use super::*;
use baylee_cards_dsl::Trigger;

#[test]
fn warping_wurm_phasing_in_adds_a_counter_only_to_the_triggering_permanent() {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let card = card_index("c54c1517-cf7c-4afb-92f8-70c9d1591b45");
    let cloudshift = card_index("6879f5ce-7a1b-4606-bad1-885779b0d456");
    for blink in [false, true] {
        let mut engine = Duel::new(SEED, forest())
            .battlefield(0, &[forest(), forest(), island(), island(), plains()])
            .hand(0, &[card, cloudshift])
            .house_rules(baylee_core::preset::HouseRules {
                rules_revision: baylee_core::preset::RULES_REVISION,
                ..baylee_core::preset::HouseRules::default()
            })
            .start();
        keep_mulligans(&mut engine);
        engine.house_rules.order_triggers = true;
        reach_main_phase(&mut engine, caster);
        cast_from_hand(&mut engine, caster, card);
        pass_until(&mut engine, |e| at_rest(e, caster));
        let wurm = on_battlefield(&engine, caster, card).unwrap();
        let original = engine.state().source_identity(wurm).unwrap();
        let phased_out = |e: &Engine<RegistryLookup>| {
            e.state()
                .object(wurm)
                .unwrap()
                .status
                .contains(Status::PHASED_OUT)
        };

        let asks_for_upkeep = |e: &Engine<RegistryLookup>| {
            matches!(
                e.pending(),
                Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::PayMana { .. },
                    ..
                } if *player == caster
            )
        };
        assert!(!phased_out(&engine));
        reach_their_main_phase(&mut engine, opponent);
        reach_their_main_phase(&mut engine, caster);
        reach_their_main_phase(&mut engine, opponent);
        assert!(phased_out(&engine));
        assert!(!engine.state().battlefield_seen().any(|id| id == wurm));

        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::Arrange {
                    player,
                    prompt: ArrangePrompt::TriggerOrder,
                    ..
                } if *player == caster
            )
        });
        assert!(!phased_out(&engine));
        assert_eq!(engine.state().source_identity(wurm).unwrap(), original);
        let triggers = engine.queued_triggers();
        assert_eq!(triggers.len(), 2);
        assert!(triggers.iter().all(|trigger| trigger.loc.source == wurm));
        let phase_in = triggers
            .iter()
            .find(|trigger| {
                matches!(
                    trigger.list.abilities.get(trigger.loc.index as usize),
                    Some(AbilityDef::Triggered {
                        trigger: Trigger::PhasesIn(_),
                        ..
                    })
                )
            })
            .expect("phase-in trigger")
            .handle;
        let upkeep = triggers
            .iter()
            .find(|t| t.handle != phase_in)
            .unwrap()
            .handle;
        engine
            .apply(
                caster,
                PlayerAction::Arrange {
                    piles: vec![vec![phase_in, upkeep]],
                },
            )
            .unwrap();
        assert_eq!(engine.state().zones.list(ZoneLocation::Stack).len(), 2);

        if blink {
            cast_from_hand(&mut engine, caster, cloudshift);
            assert!(aim_at(&mut engine, caster, wurm).contains(&wurm));
            assert_eq!(engine.state().zones.list(ZoneLocation::Stack).len(), 3);
            pass_until(&mut engine, |e| {
                e.state().zones.list(ZoneLocation::Stack).len() == 2
            });
            assert_ne!(engine.state().source_identity(wurm).unwrap(), original);
            assert_eq!(on_battlefield(&engine, caster, card), Some(wurm));
        }

        pass_until(&mut engine, asks_for_upkeep);
        let expected = u16::from(!blink);
        assert_eq!(
            engine
                .state()
                .object(wurm)
                .unwrap()
                .counters
                .get(CounterKind::P1P1),
            expected
        );
        engine.apply(caster, PlayerAction::YesNo(false)).unwrap();
        reach_main_phase(&mut engine, caster);
        assert_eq!(phased_out(&engine), !blink);
        assert_eq!(
            engine
                .state()
                .object(wurm)
                .unwrap()
                .counters
                .get(CounterKind::P1P1),
            expected
        );
    }
}
