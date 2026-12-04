//! `cards/creatures/mv_4/warping_wurm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn warping_wurm() -> CardIndex {
    card_index("c54c1517-cf7c-4afb-92f8-70c9d1591b45")
}

fn phased_out(engine: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    engine
        .state()
        .object(id)
        .unwrap()
        .status
        .contains(Status::PHASED_OUT)
}

/// Warping Wurm (`{2}{G}{U}`): 1/1 Wurm with phasing that
/// phases out at the beginning of your upkeep unless you pay `{2}{G}{U}`.
/// Declining the price phases it out.
#[test]
fn warping_wurm_phases_out_when_the_upkeep_price_is_declined() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[warping_wurm(), forest(), forest(), island(), island()])
        .start();
    keep_mulligans(&mut engine);
    let wurm = on_battlefield(&engine, p0, warping_wurm()).unwrap();
    assert!(keywords(&engine, wurm).contains(KeywordSet::PHASING));
    // Turn 1 upkeep: decline to pay {2}{G}{U} -> Warping Wurm phases out.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    reach_main_phase(&mut engine, p0);
    assert!(
        phased_out(&engine, wurm),
        "declining the price phases it out"
    );
    assert!(
        !lands_of(&engine, p0)
            .into_iter()
            .any(|l| is_tapped(&engine, l)),
        "nothing was paid"
    );
}

/// The other answer: the question names the printed price, paying it taps the
/// four lands and the Wurm stays phased in. The ability is "*your* upkeep": on
/// the opponent's upkeep no question comes (`pass_until` refuses an unexpected
/// one), and the Wurm is still there afterwards. On the controller's next
/// untap step the Phasing line takes it out, so no price is asked then either.
#[test]
fn warping_wurm_stays_in_when_the_price_is_paid_and_asks_only_on_its_controllers_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[warping_wurm(), forest(), forest(), island(), island()])
        .start();
    keep_mulligans(&mut engine);
    let wurm = on_battlefield(&engine, p0, warping_wurm()).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    let Pending::YesNo { player, prompt, .. } = engine.pending().clone() else {
        unreachable!("pass_until stopped on the question")
    };
    assert_eq!(player, p0, "\"at the beginning of *your* upkeep\"");
    assert_eq!(
        prompt,
        YesNoPrompt::PayMana {
            cost: baylee_core::mana!("{2}{G}{U}")
        },
        "the printed price"
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    tap_all_mana(&mut engine, p0);
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    reach_main_phase(&mut engine, p0);
    assert!(!phased_out(&engine, wurm), "paid, so it stays phased in");
    assert!(
        lands_of(&engine, p0)
            .into_iter()
            .all(|l| is_tapped(&engine, l)),
        "the {{2}}{{G}}{{U}} came out of the four lands"
    );

    // The opponent's turn: no question on their upkeep, the Wurm stays in.
    reach_their_main_phase(&mut engine, p1);
    assert!(
        !phased_out(&engine, wurm),
        "only its controller's untap phases it"
    );
    // Back on the controller's turn the Phasing line takes it out in the untap
    // step, so it is not there to ask for the price.
    reach_their_main_phase(&mut engine, p0);
    assert!(
        phased_out(&engine, wurm),
        "phasing: out at its controller's untap"
    );
}

#[test]
fn warping_wurm_phasing_in_adds_a_counter_only_to_the_triggering_permanent() {
    use baylee_cards_dsl::Trigger;

    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let cloudshift = card_index("6879f5ce-7a1b-4606-bad1-885779b0d456");
    for blink in [false, true] {
        let mut engine = Duel::new(SEED, forest())
            .battlefield(0, &[warping_wurm(), plains()])
            .hand(0, &[cloudshift])
            .start();
        keep_mulligans(&mut engine);
        engine.house_rules.order_triggers = true;
        let wurm = on_battlefield(&engine, caster, warping_wurm()).unwrap();
        let original = engine.state().source_identity(wurm).unwrap();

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
        pass_until(&mut engine, asks_for_upkeep);
        engine.apply(caster, PlayerAction::YesNo(false)).unwrap();
        reach_their_main_phase(&mut engine, opponent);
        assert!(phased_out(&engine, wurm));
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
        assert!(!phased_out(&engine, wurm));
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
            assert_eq!(on_battlefield(&engine, caster, warping_wurm()), Some(wurm));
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
        assert_eq!(phased_out(&engine, wurm), !blink);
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
