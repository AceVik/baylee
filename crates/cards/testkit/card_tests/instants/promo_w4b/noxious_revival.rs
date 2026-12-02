//! `Noxious Revival` — `{G/P}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn noxious_revival() -> CardIndex {
    card_index("97cabeda-9fe3-490d-99b4-4c8d87c17157")
}

/// Oracle: "Put target card from a graveyard on top of its owner's library."
#[test]
fn noxious_revival_asks_life_or_green_and_puts_target_card_on_owners_library_top() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    for pay_life in [true, false] {
        let mut engine = Duel::new(SEED, lightning_bolt())
            .hand(0, &[noxious_revival()])
            .battlefield(0, &[forest()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, p0);

        seed_graveyard(&mut engine, p1, 1);
        let target_card = partials_w1b_kit::graveyard_of(&engine, p1)[0];
        let lib_before = library_size(&engine, p1);

        let src = on_battlefield(&engine, p0, forest()).unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: src })
            .unwrap();
        cast_with_floating(&mut engine, p0, noxious_revival());

        let Pending::YesNo { prompt, .. } = engine.pending().clone() else {
            panic!("expected Phyrexian life prompt, got {:?}", engine.pending());
        };
        assert_eq!(
            prompt,
            YesNoPrompt::PayLife {
                amount: 2,
                permanent: None,
            }
        );
        engine.apply(p0, PlayerAction::YesNo(pay_life)).unwrap();
        aim_at(&mut engine, p0, target_card);
        pass_until(&mut engine, stack_is_empty);

        assert_eq!(
            partials_w1b_kit::library_of(&engine, p1).last().copied(),
            Some(target_card)
        );
        assert_eq!(library_size(&engine, p1), lib_before + 1);
        assert!(partials_w1b_kit::graveyard_of(&engine, p1).is_empty());

        let green = engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green);
        if pay_life {
            assert_eq!((life_of(&engine, p0), green), (18, 1));
        } else {
            assert_eq!((life_of(&engine, p0), green), (20, 0));
        }
    }
}

#[test]
fn noxious_revival_can_be_cast_with_zero_lands_for_two_life() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, lightning_bolt())
        .hand(0, &[noxious_revival()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p0, 1);
    let target_card = partials_w1b_kit::graveyard_of(&engine, p0)[0];
    let lib_before = library_size(&engine, p0);

    let revival = in_hand(&engine, p0, noxious_revival()).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: revival })
        .unwrap();
    partials_w1b_kit::drive(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo {
                prompt: YesNoPrompt::PayLife { amount: 2, .. },
                ..
            } => Some(PlayerAction::YesNo(true)),
            Pending::ChooseTargets { options, .. } => {
                assert!(options.contains(&target_card));
                Some(PlayerAction::ChooseTargets {
                    objects: vec![target_card],
                    players: vec![],
                })
            }
            _ => None,
        },
    );
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 18);
    assert_eq!(library_size(&engine, p0), lib_before + 1);
    assert_eq!(
        partials_w1b_kit::library_of(&engine, p0).last().copied(),
        Some(target_card)
    );
}
