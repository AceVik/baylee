//! `cards/sets/2006/src/tsp/chronosavant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::Cause;

fn chronosavant() -> CardIndex {
    card_index("969c9864-f78b-46b2-b35b-c9adaf355c2d")
}

#[test]
fn chronosavant_returns_from_graveyard_tapped_and_skips_next_turn() {
    let mut e = lk::game(SEED, &[], &[], &[chronosavant()], &[]);
    let card = in_hand(&e, lk::P0, chronosavant()).unwrap();
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            card,
            ZoneLocation::Graveyard(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    activate(&mut e, lk::P0, chronosavant(), 0);
    lk::settle(&mut e);

    let savant = lk::obj(&e, lk::P0, chronosavant());
    assert!(lk::tapped(&e, savant));
    assert_eq!(pt(&e, savant), (5, 5));

    // P1 takes Turn 2, P0's Turn 3 is skipped so P1 is active again on Turn 3.
    reach_their_main_phase(&mut e, lk::P1);
    for _ in 0..40 {
        if e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { .. })
        {
            break;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                e.apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                e.apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected pending during skipped turn: {other:?}"),
        }
    }
    assert_eq!(e.state().turn.active, lk::P1, "P0 skipped their next turn");
}
