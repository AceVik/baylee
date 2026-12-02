//! `Volt Charge` — `{2}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn volt_charge() -> CardIndex {
    card_index("c57907d1-c5a1-45c7-80a8-38fedf86dd19")
}

/// Oracle: "Volt Charge deals 3 damage to any target. Proliferate."
#[test]
fn volt_charge_deals_three_damage_and_proliferates_counters_and_poison() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let virulent_wound = card_index("6a555c10-4dc2-455d-87b4-c7fdbf3d29a6");
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[virulent_wound, volt_charge()])
        .battlefield(
            0,
            &[
                swamp(),
                mountain(),
                mountain(),
                mountain(),
                index::JACE_BELEREN,
            ],
        )
        .battlefield(1, &[index::LLANOWAR_ELVES, index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let jace = on_battlefield(&engine, p0, index::JACE_BELEREN).unwrap();
    partials_w1b_kit::set_loyalty(&mut engine, p0, jace, 4);
    let elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // Give P1 1 poison counter via Virulent Wound.
    let sw = on_battlefield(&engine, p0, swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: sw })
        .unwrap();
    cast_with_floating(&mut engine, p0, virulent_wound);
    aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].poison, 1);

    // Cast Volt Charge killing 3/3 Hill Giant and proliferating Jace + P1's poison.
    let mtn_ids: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0 && o.card.is_some_and(|c| c.index == mountain())
            })
        })
        .collect();
    for id in mtn_ids {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, volt_charge());
    aim_at(&mut engine, p0, giant);

    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            prompt: ChoicePrompt::Proliferate,
            options,
            ..
        } => {
            assert!(options.contains(&jace));
            Some(PlayerAction::ChooseObjects {
                objects: vec![jace],
            })
        }
        Pending::YesNo {
            prompt: YesNoPrompt::ProliferatePlayer { player },
            ..
        } => Some(PlayerAction::YesNo(*player == p1)),
        _ => None,
    });

    assert!(in_graveyard(&engine, p1, index::HILL_GIANT).is_some());
    assert_eq!(partials_w1b_kit::loyalty(&engine, jace), 5);
    assert_eq!(engine.state().players[1].poison, 2);
    assert_eq!(engine.state().players[0].poison, 0);
}

#[test]
fn volt_charge_deals_three_damage_to_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[volt_charge()])
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, volt_charge());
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

    assert_eq!(life_of(&engine, p1), 17);
}
