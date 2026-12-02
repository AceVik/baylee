//! `Fuel for the Cause` — `{2}{U}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fuel_for_the_cause() -> CardIndex {
    card_index("667cffdd-8951-4223-8895-fa46e9f14b96")
}

/// Oracle: "Counter target spell, then proliferate."
#[test]
fn fuel_for_the_cause_counters_spell_and_proliferates_permanent_and_player_counters() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let swell_of_courage = card_index("60033841-71c7-4370-a2bc-e570a5c100ea");
    let virulent_wound = card_index("6a555c10-4dc2-455d-87b4-c7fdbf3d29a6");
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[swell_of_courage, virulent_wound, fuel_for_the_cause()])
        .hand(1, &[index::HILL_GIANT])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                swamp(),
                island(),
                island(),
                island(),
                island(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(
            1,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::LLANOWAR_ELVES,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();

    // Put a +1/+1 counter on P0's Grizzly Bears (Reinforce 1) and a poison counter on P1 (Virulent Wound on 1/1).
    for (land, count) in [(plains(), 3_usize), (swamp(), 1_usize)] {
        let mut tapped = 0;
        for id in engine.state().zones.list(ZoneLocation::Battlefield).clone() {
            if tapped == count {
                break;
            }
            if engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == land))
            {
                engine
                    .apply(p0, PlayerAction::ActivateManaAbility { source: id })
                    .unwrap();
                tapped += 1;
            }
        }
    }
    let swell = in_hand(&engine, p0, swell_of_courage).unwrap();
    let ab = partials_w1b_kit::offered(&engine, swell)[0];
    partials_w1b_kit::activate_object(&mut engine, p0, swell, ab);
    partials_w1b_kit::drive(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::ChooseNumber { .. } => Some(PlayerAction::ChooseNumber(1)),
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            }),
            _ => None,
        },
    );
    pass_until(&mut engine, stack_is_empty);

    cast_with_floating(&mut engine, p0, virulent_wound);
    aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
    assert_eq!(engine.state().players[1].poison, 1);

    // On P1's main phase, P1 casts Hill Giant -> P0 counters with Fuel for the Cause and proliferates both!
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, index::HILL_GIANT);
    let giant_spell = on_stack(&engine, index::HILL_GIANT).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    cast_from_hand(&mut engine, p0, fuel_for_the_cause());
    aim_at(&mut engine, p0, giant_spell);

    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            prompt: ChoicePrompt::Proliferate,
            ..
        } => Some(PlayerAction::ChooseObjects {
            objects: vec![bears],
        }),
        Pending::YesNo {
            prompt: YesNoPrompt::ProliferatePlayer { player },
            ..
        } => Some(PlayerAction::YesNo(*player == p1)),
        _ => None,
    });

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, giant_spell),
        Zone::Graveyard
    );
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        2
    );
    assert_eq!(engine.state().players[1].poison, 2);
}
