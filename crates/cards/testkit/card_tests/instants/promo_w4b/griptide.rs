//! `Griptide` — `{3}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn griptide() -> CardIndex {
    card_index("5a6bbc45-6cb8-40ff-9f7c-7b2c5713dd78")
}

/// Oracle: "Put target creature on top of its owner's library."
#[test]
fn griptide_puts_target_creature_on_top_of_its_owners_library() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let act_of_aggression = card_index("9d7624ea-ffff-470b-928b-bbac66ddbd1c");
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[act_of_aggression, griptide()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let p0_lib_before = library_size(&engine, p0);
    let p1_lib_before = library_size(&engine, p1);

    // P0 temporarily steals P1's Hill Giant, then Griptides it: goes to OWNER's (P1's) library top!
    cast_from_hand(&mut engine, p0, act_of_aggression);
    partials_w1b_kit::drive(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo {
                prompt: YesNoPrompt::PayLife { .. },
                ..
            } => Some(PlayerAction::YesNo(false)),
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            }),
            _ => None,
        },
    );
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::controller_of(&engine, giant), p0);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    // Keep simple: Griptide on P1's creature (stolen creature returned at cleanup, so re-test owner via control_magic!).
    // Actually casting Griptide right after Act of Aggression in the SAME main phase works!
    let mut engine2 = Duel::new(SEED, island())
        .hand(0, &[act_of_aggression, griptide()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine2);
    reach_main_phase(&mut engine2, p0);
    let giant2 = on_battlefield(&engine2, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine2, p0, act_of_aggression);
    partials_w1b_kit::drive(
        &mut engine2,
        |e| matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo {
                prompt: YesNoPrompt::PayLife { .. },
                ..
            } => Some(PlayerAction::YesNo(false)),
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![giant2],
                players: vec![],
            }),
            _ => None,
        },
    );
    pass_until(&mut engine2, stack_is_empty);
    assert_eq!(partials_w1b_kit::controller_of(&engine2, giant2), p0);

    cast_with_floating(&mut engine2, p0, griptide());
    aim_at(&mut engine2, p0, giant2);
    pass_until(&mut engine2, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine2, giant2), Zone::Library);
    assert_eq!(library_size(&engine2, p0), p0_lib_before);
    assert_eq!(library_size(&engine2, p1), p1_lib_before + 1);
    assert_eq!(
        *partials_w1b_kit::library_of(&engine2, p1).last().unwrap(),
        giant2,
        "placed on top of owner's (P1's) library, not controller's (P0's)"
    );
}
