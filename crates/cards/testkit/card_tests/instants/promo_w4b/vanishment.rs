//! `Vanishment` — `{4}{U}` instant with miracle `{U}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn vanishment() -> CardIndex {
    card_index("a2ae1a1b-5c4f-46ed-90da-bd50ca914e7c")
}

/// Oracle: "Put target nonland permanent on top of its owner's library. Miracle {U}"
#[test]
fn vanishment_miracles_for_one_blue_and_tucks_nonland_on_top_of_library() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[vanishment()])
        .battlefield(0, &[island()])
        .battlefield(1, &[island(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let opp_island = on_battlefield(&engine, p1, island()).unwrap();
    partials_w1b_kit::replace_library(&mut engine, p0, &[vanishment()]);

    let mut miracle_answered = false;
    let mut spell_cast = false;
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::RevealForMiracle { .. },
                ..
            } => {
                assert_eq!(player, p0);
                engine.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::Miracle { .. },
                ..
            } => {
                assert_eq!(player, p0);
                miracle_answered = true;
                engine.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::ChooseTargets { options, .. } if miracle_answered => {
                assert!(options.contains(&ring));
                assert!(!options.contains(&opp_island));
                aim_at(&mut engine, p0, ring);
            }
            Pending::Priority { player, .. } if engine.payment_window().is_some() => {
                assert_eq!(player, p0);
                tap_all_mana(&mut engine, p0);
                engine.apply(p0, PlayerAction::PassPriority).unwrap();
                spell_cast = true;
                break;
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected pending during miracle: {other:?}"),
        }
    }

    assert!(miracle_answered && spell_cast);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, sol_ring()).is_none());
    assert_eq!(
        partials_w1b_kit::library_of(&engine, p1).last().copied(),
        Some(ring)
    );
    assert!(in_graveyard(&engine, p0, vanishment()).is_some());
}

#[test]
fn vanishment_hardcast_tucks_opponent_creature_and_excludes_lands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[vanishment()])
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .battlefield(1, &[island(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let opp_island = on_battlefield(&engine, p1, island()).unwrap();

    cast_from_hand(&mut engine, p0, vanishment());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&opp_bears));
    assert!(!options.contains(&opp_island));

    aim_at(&mut engine, p0, opp_bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none());
    assert_eq!(
        partials_w1b_kit::library_of(&engine, p1).last().copied(),
        Some(opp_bears)
    );
}
