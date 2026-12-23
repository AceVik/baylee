//! Early Harvest: the basic lands of the player it targets, and only those.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("32001382-3079-4bbe-8d86-05da654c0d1a")
}

/// "Target player untaps all basic lands they control."
#[test]
fn it_untaps_the_target_players_basic_lands() {
    let brass = index::CITY_OF_BRASS;
    for target in [P0, P1] {
        let board = [forest(), plains(), brass];
        let mut e = kit::game_now(SEED, &board, &board, &[card()], &[]);
        for seat in [P0, P1] {
            for land in board {
                let id = kit::obj(&e, seat, land);
                let state = e.dev_state_mut(P0).unwrap();
                state.object_mut(id).unwrap().status.insert(Status::TAPPED);
            }
        }
        e.refresh_offer();
        kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        cast_with_floating(&mut e, P0, card());
        kit::aim_player(&mut e, target);
        kit::settle(&mut e);
        for seat in [P0, P1] {
            for land in board {
                let untapped = seat == target && land != brass;
                assert_eq!(!kit::tapped(&e, kit::obj(&e, seat, land)), untapped);
            }
        }
    }
}

/// Until rules revision 5 only its caster could be the target
/// (`COMPAT(rules_revision 6)`): a game below 6 asks for no player.
#[test]
fn a_game_at_revision_five_untaps_the_casters_lands() {
    let mut e = kit::game_at(5, SEED, &[forest()], &[forest()], &[card()], &[]);
    let lands = [P0, P1].map(|seat| kit::obj(&e, seat, forest()));
    for land in lands {
        let state = e.dev_state_mut(P0).unwrap();
        let object = state.object_mut(land).unwrap();
        object.status.insert(Status::TAPPED);
    }
    e.refresh_offer();
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P0, card());
    if matches!(
        e.pending(),
        Pending::ChoosePlayer { .. } | Pending::ChooseTargets { .. }
    ) {
        kit::aim_player(&mut e, P0);
    }
    kit::settle(&mut e);
    assert_eq!(lands.map(|land| kit::tapped(&e, land)), [false, true]);
}
