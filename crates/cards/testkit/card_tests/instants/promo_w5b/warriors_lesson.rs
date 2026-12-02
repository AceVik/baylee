//! `Warriors' Lesson` — `{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn warriors_lesson() -> CardIndex {
    card_index("1d4605c0-47c5-4561-ab53-9cff677330aa")
}

/// Oracle: "Until end of turn, up to two target creatures you control each gain \"Whenever this creature deals combat damage to a player, draw a card.\""
#[test]
fn warriors_lesson_grants_combat_damage_draw_trigger_to_up_to_two_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[warriors_lesson()])
        .battlefield(
            0,
            &[
                forest(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
                index::LLANOWAR_ELVES,
            ],
        )
        .battlefield(1, &[index::SCATHE_ZOMBIES])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let elves = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();
    let opp_zombie = on_battlefield(&engine, p1, index::SCATHE_ZOMBIES).unwrap();

    cast_from_hand(&mut engine, p0, warriors_lesson());
    let Pending::ChooseTargets {
        min, max, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 2));
    assert!(!options.contains(&opp_zombie));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, vanguard],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let lib_before = library_size(&engine, p0);
    partials_w1b_kit::declare_attack(&mut engine, &[bears, vanguard, elves], p1);
    partials_w1b_kit::drive(
        &mut engine,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| match pending {
            Pending::ChooseBlockers { .. } => {
                Some(PlayerAction::DeclareBlockers { blockers: vec![] })
            }
            _ => None,
        },
    );

    assert_eq!(life_of(&engine, p1), 15);
    assert_eq!(library_size(&engine, p0), lib_before - 2);

    // Next own turn the granted trigger has worn off.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    let lib_next = library_size(&engine, p0);
    partials_w1b_kit::declare_attack(&mut engine, &[bears], p1);
    partials_w1b_kit::drive(
        &mut engine,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| match pending {
            Pending::ChooseBlockers { .. } => {
                Some(PlayerAction::DeclareBlockers { blockers: vec![] })
            }
            _ => None,
        },
    );
    assert_eq!(library_size(&engine, p0), lib_next);
}
