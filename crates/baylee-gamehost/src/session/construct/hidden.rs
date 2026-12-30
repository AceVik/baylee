//! No lens can inspect the deal, including the owner's and the administrator's.
use super::Session;
use baylee_core::ids::PlayerId;
use baylee_core::preset::{
    GamePreset, HiddenTeamsSettings, HouseRules, SeatController, SpecialGameType,
};
use baylee_engine::choice::{Pending, PlayerAction, timeout_answer};
use baylee_view::{AdministratorSender, SeatSetting, ViewReader, ViewSender, digest};

fn preset() -> GamePreset {
    let deck = baylee_cards::decks::from_lines("sea", &["60 Island".into()], &[], &[]).unwrap();
    let mut setup = baylee_cards::decks::preset_for_all(11, &[&deck; 6]);
    setup.house_rules = HouseRules {
        game_type: Some(SpecialGameType::HiddenTeams(HiddenTeamsSettings {
            sizes: vec![2, 2, 2],
            top_cards: 1,
        })),
        ..HouseRules::for_a_table()
    };
    for seat in &mut setup.seats {
        seat.controller = SeatController::Open;
    }
    setup
}

fn next(game: &Session) -> (PlayerId, PlayerAction) {
    let action = match game.pending() {
        Pending::Priority { legal, .. } if !legal.lands.is_empty() => PlayerAction::PlayLand {
            card: legal.lands[0],
        },
        pending => timeout_answer(pending).unwrap(),
    };
    (game.pending().asked().unwrap(), action)
}

fn seats() -> impl Iterator<Item = PlayerId> {
    (0..6).map(PlayerId::new)
}

#[test]
fn from_the_deal_through_every_reveal_all_lenses_are_byte_identical_for_unrevealed_swaps() {
    let (mut a, mut b) = (
        Session::new(&preset()).unwrap(),
        Session::new(&preset()).unwrap(),
    );
    let mut streams = vec![(ViewSender::default(), ViewSender::default()); 6];
    let (mut admin_a, mut admin_b) = (
        AdministratorSender::default(),
        AdministratorSender::default(),
    );
    let mut previous = 0;
    let mut swaps = 0;
    for _ in 0..800 {
        let facts = a.spectator_view().table.unwrap().division.unwrap();
        let hidden: Vec<_> = seats().filter(|&p| facts.team(p).is_none()).collect();
        let shown = 6 - hidden.len();
        assert!(shown == previous || shown == previous + 1);
        previous = shown;
        // Find two still different assignments without ever reading them.
        let pair = hidden.first().and_then(|&p| {
            hidden.iter().copied().skip(1).find_map(|q| {
                b.engine.state.swap_hidden_teams_for_tests(p, q);
                (a.snapshot_hash() != b.snapshot_hash()).then_some((p, q))
            })
        });
        if pair.is_some() {
            swaps += 1;
        }
        assert_eq!(
            crate::record::seen(a.state()),
            crate::record::seen(b.state())
        );
        assert_eq!(a.spectator_envelopes(), b.spectator_envelopes());
        assert_eq!(a.unseen_envelopes(), b.unseen_envelopes());
        assert_eq!(
            a.administrator_envelope(&mut admin_a, &[]),
            b.administrator_envelope(&mut admin_b, &[])
        );
        for (seat, (left, right)) in seats().zip(&mut streams) {
            let (va, vb) = (a.seat_view(seat), b.seat_view(seat));
            assert_eq!(va.my_role, None);
            assert_eq!(va.table.unwrap().division, Some(facts));
            assert!(va.shared_hands.is_empty());
            assert_eq!(a.snapshot(seat), b.snapshot(seat));
            assert_eq!(digest(&va), digest(&vb));
            assert_eq!(left.next(&va), right.next(&vb));
        }
        let (seat, action) = next(&a);
        let house = baylee_ai::HeuristicAgent::new(baylee_core::preset::AIProfile::default());
        let [left, right] = [&a, &b].map(|g| g.agent_view(seat, g.pending()));
        assert_eq!(left, right);
        assert_eq!(
            baylee_core::wire::encode(&house.act(&left, a.pending())),
            baylee_core::wire::encode(&house.act(&right, b.pending()))
        );
        if let Some((p, q)) = pair {
            b.engine.state.swap_hidden_teams_for_tests(p, q);
        }
        if hidden.is_empty() {
            assert!(swaps > 20);
            return;
        }
        assert_eq!(
            a.act(seat, action.clone()).unwrap(),
            b.act(seat, action).unwrap()
        );
    }
    panic!("only {previous} players drew");
}

#[test]
fn hidden_teams_binding_and_remaining_count_never_change_a_frame_digest_log_or_loop_stop() {
    let mut setup = preset();
    if let Some(SpecialGameType::HiddenTeams(d)) = &mut setup.house_rules.game_type {
        d.top_cards = 10;
    }
    let mut game = Session::new(&setup).unwrap();
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.act(player, PlayerAction::MulliganKeep).unwrap();
    }
    let original = game.snapshot_hash();
    let public = game.state().loop_signature();
    // The first spectator frame also carries the log since the deal.
    let _ = game.spectator_envelopes();
    let spectators = game.spectator_envelopes();
    let administrator = game.administrator_envelope(&mut AdministratorSender::default(), &[]);
    let seen = crate::record::seen(game.state());
    let snapshots: Vec<_> = seats().map(|p| game.snapshot(p)).collect();
    for n in [10, 6, 1, 0] {
        game.engine.state.rebind_for_tests(PlayerId::new(1), n);
        assert_ne!(original, game.snapshot_hash());
        assert_eq!(public, game.state().loop_signature());
        assert_eq!(seen, crate::record::seen(game.state()));
        assert_eq!(spectators, game.spectator_envelopes());
        assert_eq!(
            administrator,
            game.administrator_envelope(&mut AdministratorSender::default(), &[])
        );
        assert_eq!(
            snapshots,
            seats().map(|p| game.snapshot(p)).collect::<Vec<_>>()
        );
    }
}

#[test]
fn only_plain_teammates_may_show_each_other_their_hands_and_they_are_still_opponents() {
    let mut game = Session::new(&preset()).unwrap();
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.act(player, PlayerAction::MulliganKeep).unwrap();
    }
    let last = PlayerId::new(5);
    let show = |target| SeatSetting::ShareHand(std::iter::once(target).collect());
    for seat in seats().take(5) {
        assert!(game.seat_setting(last, show(seat)).is_err());
    }
    for seat in seats().take(5) {
        game.engine.state.draw_cards(seat, 1);
    }
    let facts = game.spectator_view().table.unwrap().division.unwrap();
    let mate = facts.may_show(last).iter().next().unwrap();
    assert_eq!(facts.team(last), None);
    assert_eq!(facts.may_show(last).len(), 1);
    for seat in seats().take(5) {
        assert_eq!(game.seat_setting(last, show(seat)).is_ok(), seat == mate);
    }
    game.seat_setting(mate, show(last)).unwrap();
    for (a, b) in [(mate, last), (last, mate)] {
        assert!(game.state().is_opponent(a, b));
        assert_eq!(game.seat_view(a).shared_hands[0].player, b);
    }
    game.engine.state.draw_cards(last, 1);
    assert!(!game.state().is_opponent(mate, last));
}

#[test]
fn the_teams_of_departed_players_are_seen_only_in_the_final_frame_of_every_replay() {
    use crate::replay::{Perspective, Verify, project};
    use baylee_protocol::v1::envelope::Msg;
    use std::ops::ControlFlow;
    let mut game = Session::new_recorded(&preset(), crate::record::this_build()).unwrap();
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.act(player, PlayerAction::MulliganKeep).unwrap();
    }
    for seat in seats() {
        if matches!(game.pending(), Pending::GameOver(_)) {
            break;
        }
        assert!(
            game.spectator_view()
                .table
                .unwrap()
                .division
                .unwrap()
                .revealed
                .iter()
                .all(Option::is_none)
        );
        game.act(seat, PlayerAction::Concede).unwrap();
    }
    let table = game.spectator_view().table.unwrap();
    assert!(seats().all(|p| table.division.unwrap().team(p).is_some()));
    let bytes = game.take_record();
    let me = PlayerId::new(0);
    for lens in [
        Perspective::Public,
        Perspective::Seat(me),
        Perspective::AllHands(me),
    ] {
        let mut reader = ViewReader::default();
        let mut seen = Vec::new();
        project(
            &bytes,
            vec![String::new(); 6],
            lens,
            Verify::Stop,
            |moment| {
                for frame in moment.frames {
                    if let Some(Msg::StateDelta(delta)) = frame.msg
                        && let Some(view) = reader.read(&delta.view_frame).unwrap()
                    {
                        assert_eq!(view.my_role, None);
                        seen.push(view.table.unwrap());
                    }
                }
                ControlFlow::Continue(())
            },
        )
        .unwrap();
        assert_eq!(seen.pop(), Some(table));
        assert!(!seen.is_empty());
        assert!(
            seen.iter()
                .all(|t| t.division.unwrap().revealed.iter().all(Option::is_none))
        );
    }
}
