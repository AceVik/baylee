//! `cards/2003/src/scg/decree_of_silence.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn decree_of_silence() -> CardIndex {
    card_index("920684d0-aef3-4408-a66b-a0c9394c58f4")
}

/// `Decree of Silence` ({6}{U}{U}, Enchantment):
/// Counters the first three spells an opponent casts, adding one depletion
/// counter each time and sacrificing itself at three; the fourth spell resolves.
#[test]
fn decree_of_silence_counters_three_opponent_spells_then_sacrifices() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[decree_of_silence()])
        .battlefield(1, &[mountain(), mountain(), mountain(), mountain()])
        .hand(1, &[shock(), shock(), lightning_bolt(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let decree = on_battlefield(&engine, p0, decree_of_silence()).unwrap();
    let mountains = all_on_battlefield(&engine, p1, mountain());

    // First two Shocks add depletion counters 1 -> 2 while Decree remains on the battlefield.
    for (idx, spell) in [(0, shock()), (1, shock())] {
        tap_mana_where(&mut engine, p1, |id| id == mountains[idx]);
        cast_with_floating(&mut engine, p1, spell);
        engine
            .apply(
                p1,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![p0],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(counters_on(&engine, decree, counters::DEPLETION), 2);
    assert!(on_battlefield(&engine, p0, decree_of_silence()).is_some());

    // Third spell counters, hits 3 depletion counters, and sacrifices Decree of Silence.
    tap_mana_where(&mut engine, p1, |id| id == mountains[2]);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        life_of(&engine, p0),
        20,
        "all three burn spells were countered"
    );
    assert!(in_graveyard(&engine, p0, decree_of_silence()).is_some());

    // Fourth spell (Ornithopter/Gray Ogre? Need 3 mana: untap on next P1 turn!) resolves now.
    reach_their_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, gray_ogre());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());
}

/// Cycling `{4}{U}{U}` draws a card and lets you counter target spell on stack.
#[test]
fn decree_of_silence_cycling_draws_and_counters_target_spell() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), island(), island()],
        )
        .battlefield(1, &[mountain()])
        .hand(0, &[decree_of_silence()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    let bolt = on_stack(&engine, lightning_bolt()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    let lib_before = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, decree_of_silence(), 0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bolt],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert!(in_graveyard(&engine, p0, decree_of_silence()).is_some());
    assert!(in_graveyard(&engine, p1, lightning_bolt()).is_some());
    assert_eq!(life_of(&engine, p0), 20);
}
