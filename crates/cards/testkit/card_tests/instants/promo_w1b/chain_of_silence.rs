//! `cards/instants/promo_w1b/chain_of_silence.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn chain_of_silence() -> CardIndex {
    card_index("d7b476ed-fc50-4804-8375-488a9e2ab184")
}

#[test]
fn chain_of_silence_prevents_combat_and_noncombat_damage_and_sacrificing_land_copies() {
    let mut engine = lk::game(
        SEED,
        &[index::PRODIGAL_SORCERER],
        &[index::CRAW_WURM, forest()],
        &[chain_of_silence()],
        &[],
    );
    let prodigal = lk::obj(&engine, lk::P0, index::PRODIGAL_SORCERER);
    let wurm = lk::obj(&engine, lk::P1, index::CRAW_WURM);
    let p1_forest = lk::obj(&engine, lk::P1, forest());

    // Advance to P1's turn and declare Craw Wurm attacking P0.
    kit::attack_on_their_turn(&mut engine, lk::P1, &[wurm], lk::P0);
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, lk::P0, chain_of_silence());
    lk::aim(&mut engine, &[wurm], &[]);

    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::ChooseCards { player, .. } => {
                let objs = if player == lk::P1 {
                    vec![p1_forest]
                } else {
                    vec![]
                };
                engine
                    .apply(player, PlayerAction::ChooseObjects { objects: objs })
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine
                    .apply(player, PlayerAction::YesNo(player == lk::P1))
                    .unwrap();
            }
            Pending::ChooseTargets { player, .. } => {
                assert_eq!(player, lk::P1);
                lk::aim(&mut engine, &[prodigal], &[]);
            }
            _ => break,
        }
    }

    // Combat ends with Craw Wurm's 6 combat damage completely prevented.
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(lk::life(&engine, lk::P0), 20);
    assert!(in_graveyard(&engine, lk::P1, forest()).is_some());

    // Noncombat ping from P1-targeted Prodigal Sorcerer is also prevented this turn.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let sorc_ab = kit::offered(&engine, prodigal)[0];
    kit::activate_object(&mut engine, lk::P0, prodigal, sorc_ab);
    lk::aim(&mut engine, &[], &[lk::P1]);
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 20);
}

#[test]
fn chain_of_silence_without_land_sacrifice_does_not_copy() {
    let mut engine = lk::game(
        SEED,
        &[index::PRODIGAL_SORCERER],
        &[gray_ogre(), forest()],
        &[chain_of_silence()],
        &[],
    );
    let prodigal = lk::obj(&engine, lk::P0, index::PRODIGAL_SORCERER);
    let ogre = lk::obj(&engine, lk::P1, gray_ogre());

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, lk::P0, chain_of_silence());
    lk::aim(&mut engine, &[ogre], &[]);

    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::ChooseCards { player, .. } => {
                engine
                    .apply(player, PlayerAction::ChooseObjects { objects: vec![] })
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            _ => break,
        }
    }
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, lk::P1, forest()).is_some());
    let sorc_ab = kit::offered(&engine, prodigal)[0];
    kit::activate_object(&mut engine, lk::P0, prodigal, sorc_ab);
    lk::aim(&mut engine, &[], &[lk::P1]);
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 19);
}
