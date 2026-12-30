use super::super::{star::resolve_as, theirs};
use super::{PlayerAction, game, p};
use crate::{
    choice::Pending,
    event::{GameEvent, LossReason},
    win::Victor,
};
use baylee_cards_dsl::Effect;
use baylee_core::generated::index::GRIZZLY_BEARS;

#[test]
fn cr809_5_leave_from_each_chair() {
    for seat in 0..6 {
        let mut g = game(&[]);
        g.apply(p(seat), PlayerAction::Concede).unwrap();
        let emperor = seat % 3 == 1;
        for i in 0..6 {
            assert_eq!(
                g.state.has_left(p(i)),
                i == seat || emperor && i / 3 == seat / 3
            );
        }
        if emperor {
            assert_eq!(
                g.game_result().unwrap().winner,
                Some(Victor::Team(2 - seat / 3))
            );
            assert_eq!(
                g.state.players[usize::from(seat - 1)].loss,
                Some(LossReason::Emperor)
            );
        } else {
            assert!(g.game_result().is_none());
        }
    }
}

#[test]
fn both_emperors_can_lose_in_one_sba() {
    let mut g = game(&[]);
    g.state.players[1].life = 0;
    g.state.players[4].life = 0;
    crate::sba::run(&mut g.state, &super::RegistryLookup);
    assert_eq!(g.game_result().unwrap().winner, None);
    assert!(g.state.players.iter().all(crate::state::Player::has_lost));
}

#[test]
fn cr801_14_win_removes_only_local_opponents() {
    let mut g = game(&[]);
    resolve_as(&mut g, p(1), vec![Effect::WinGame]);
    assert!(g.game_result().is_none());
    assert!(g.state.has_left(p(3)) && g.state.has_left(p(5)));
    g.state.freeze_influence();
    resolve_as(&mut g, p(1), vec![Effect::WinGame]);
    assert_eq!(g.game_result().unwrap().winner, Some(Victor::Team(1)));
}

#[test]
fn cr801_15_the_team_draws_with_its_emperor() {
    let mut g = game(&[]);
    resolve_as(&mut g, p(0), vec![Effect::DrawGame]);
    assert_eq!(g.game_result().unwrap().winner, Some(Victor::Team(2)));
    assert_eq!(
        g.state.emperor_drawn().unwrap(),
        [0, 1, 2, 5].map(p).into_iter().collect()
    );
    assert!(g.state.players.iter().all(|s| !s.has_lost()));
    assert!(g.state.has_left(p(5)));
    assert!(!g.state.has_left(p(3)));
}

#[test]
fn cr801_16_only_object_controllers_in_the_period_count() {
    for participants in [vec![0], vec![0, 3]] {
        let mut g = game(&[GRIZZLY_BEARS]);
        for seat in [4].iter().chain(&participants) {
            let source = theirs(&g, p(*seat), GRIZZLY_BEARS);
            g.state.journal.record(GameEvent::AbilityTriggered {
                object: source,
                source,
                ability_index: 0,
                controller: p(*seat),
            });
            if *seat == 4 {
                g.state.mark_loop_start();
            }
        }
        assert!(g.on_loop_detected(2));
        let Pending::GameOver(result) = g.pending() else {
            panic!()
        };
        assert_eq!(
            result.winner,
            (participants.len() == 1).then_some(Victor::Team(2))
        );
    }
}
