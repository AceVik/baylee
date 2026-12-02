//! `Saving Grasp` — `{U}` instant with flashback `{W}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn saving_grasp() -> CardIndex {
    card_index("f7a4458a-7e8a-46bb-b62d-991c606c7a15")
}

/// Oracle: "Return target creature you own to your hand. Flashback {W}"
#[test]
fn saving_grasp_returns_owned_stolen_creature_and_flashes_back_from_graveyard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let act_of_aggression = card_index("9d7624ea-ffff-470b-928b-bbac66ddbd1c");
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[saving_grasp()])
        .hand(1, &[act_of_aggression])
        .battlefield(
            0,
            &[
                island(),
                plains(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(
            1,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::LLANOWAR_ELVES,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let van = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();

    // P1 steals P0's Grizzly Bears with Act of Aggression.
    let mtn_ids: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p1 && o.card.is_some_and(|c| c.index == mountain())
            })
        })
        .collect();
    for id in mtn_ids {
        engine
            .apply(p1, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p1, act_of_aggression);
    partials_w1b_kit::drive(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo {
                prompt: YesNoPrompt::PayLife { .. },
                ..
            } => Some(PlayerAction::YesNo(false)),
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            }),
            _ => None,
        },
    );
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::controller_of(&engine, bears), p1);

    // P1 passes priority so P0 can respond and rescue the stolen Bears they still own.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    let p0_island = on_battlefield(&engine, p0, island()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: p0_island })
        .unwrap();
    cast_with_floating(&mut engine, p0, saving_grasp());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&bears), "owned stolen Bears is legal");
    assert!(options.contains(&van));
    assert!(
        !options.contains(&opp_elves),
        "opponent-owned creature excluded"
    );

    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, index::GRIZZLY_BEARS).is_some());
    let grasp_gy = in_graveyard(&engine, p0, saving_grasp()).unwrap();

    // Flashback {W} returns Elite Vanguard and exiles Saving Grasp.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    let p0_plains = on_battlefield(&engine, p0, plains()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: p0_plains })
        .unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: grasp_gy })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    aim_at(&mut engine, p0, van);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, index::ELITE_VANGUARD).is_some());
    assert_eq!(partials_w1b_kit::zone_of(&engine, grasp_gy), Zone::Exile);
}
