use super::*;

fn table() -> EngineRunner {
    let mut preset = duel(0);
    preset.seats.push(preset.seats[0].clone());
    for seat in &mut preset.seats {
        seat.controller = baylee_core::preset::SeatController::Open;
    }
    let mut runner = EngineRunner::new();
    setup(&mut runner, &preset);
    for seat in 0..3 {
        sit(&mut runner, seat);
    }
    runner
}

fn ended(out: &[Envelope]) -> Vec<u32> {
    out.iter()
        .filter_map(|env| match &env.msg {
            Some(v1::envelope::Msg::SeatParticipationEnded(ended)) => Some(&ended.seats),
            _ => None,
        })
        .flatten()
        .copied()
        .collect()
}

#[test]
fn concession_releases_only_that_participant_while_others_keep_playing() {
    let mut runner = table();
    let out = act(&mut runner, 0, &PlayerAction::Concede);
    assert_eq!(ended(&out), [0]);
    assert!(!runner.ended, "the other two players still play");
    assert!(runner.session().unwrap().has_left(PlayerId::new(0)));
    assert!(ended(&act(&mut runner, 0, &PlayerAction::Concede)).is_empty());
    assert!(ended(&runner.ending()).is_empty(), "reported only once");
}

#[test]
fn an_eliminated_viewer_sees_the_pause_without_running_the_reconnect_clock() {
    let mut runner = table();
    act(&mut runner, 0, &PlayerAction::Concede);
    detach(&mut runner, 1);
    let waiting = clock_of(&runner, 1).expect("player 2 is still playing");
    assert_eq!(waiting.what, Deadline::StandIn);

    let paused = detach(&mut runner, 2);
    let view = last_view(&paused, 0).expect("the eliminated player is still watching");
    assert_eq!(view.seat, PlayerId::new(0));
    assert!(view.hand.is_empty() && view.shared_hands.is_empty());
    assert!(view.lost.contains(&baylee_view::LostSeat {
        seat: PlayerId::new(2),
        remaining_ms: None,
    }));
    let hold = on_clock(&runner).expect("the pause must be bounded");
    assert_eq!((hold.what, hold.secs), (Deadline::Hold, HOLD_SECS));
    assert!(runner.timeout(waiting).is_empty(), "the old clock expired");
    assert!(matches!(
        runner.session().unwrap().seat_kind(PlayerId::new(1)),
        Some(SeatKind::Human)
    ));

    let back = attach(&mut runner, 1);
    assert!(last_view(&back, 0).is_some());
    assert_eq!(clock_of(&runner, 2).unwrap().what, Deadline::StandIn);
}

#[test]
fn an_eliminated_viewer_leaves_silently_without_a_stand_in() {
    for intentional in [false, true] {
        let mut runner = table();
        act(&mut runner, 0, &PlayerAction::Concede);
        let out = if intentional {
            leave(&mut runner, 0)
        } else {
            detach(&mut runner, 0)
        };
        assert!(out.is_empty());
        assert!(!runner.attached.contains(&0));
        assert!(!runner.lost.contains(&0));
        assert!(matches!(
            runner.session().unwrap().seat_kind(PlayerId::new(0)),
            Some(SeatKind::Human)
        ));
        let next = act(&mut runner, 1, &PlayerAction::MulliganKeep);
        assert!(last_view(&next, 0).is_none());
        assert!(last_view(&next, 2).is_some());
    }
}

#[test]
fn the_terminal_report_marks_a_winning_teammate_who_conceded_at_positive_life() {
    let mut preset = two_humans(0);
    preset.seats.extend_from_within(..);
    for (spec, (team, life)) in preset
        .seats
        .iter_mut()
        .zip([(0, 3), (0, 6), (1, 5), (1, 8)])
    {
        spec.team = Some(team);
        spec.starting_life = Some(life);
    }
    let mut runner = EngineRunner::new();
    setup(&mut runner, &preset);
    for seat in 0..4 {
        sit(&mut runner, seat);
    }
    assert_eq!(runner.session().unwrap().final_life(), [3, 6, 5, 8]);
    act(&mut runner, 0, &PlayerAction::Concede);
    assert_eq!(runner.session().unwrap().state().players[0].life, 3);
    act(&mut runner, 2, &PlayerAction::Concede);
    let out = act(&mut runner, 3, &PlayerAction::Concede);
    let ended = out
        .iter()
        .find_map(|frame| match &frame.msg {
            Some(v1::envelope::Msg::GameEnded(ended)) => Some(ended),
            _ => None,
        })
        .unwrap();
    assert_eq!(ended.winners, [0, 1]);
    assert_eq!(ended.final_life, [0, 6, 0, 0]);
    assert_eq!(ended.eliminated, [true, false, true, true]);
    // The other team gave up; that one of the winners did too changes nothing.
    assert_eq!(ended.reason, "Conceded");
}

/// The gateway counts how games end by this word: a game somebody lost to
/// their life is not one that was given up, though somebody else did.
#[test]
fn a_game_counts_as_given_up_only_when_everybody_who_lost_it_gave_up() {
    let reason = |lives: [i32; 3]| {
        let mut preset = two_humans(0);
        preset.seats.push(preset.seats[1].clone());
        for (spec, life) in preset.seats.iter_mut().zip(lives) {
            spec.starting_life = Some(life);
        }
        let mut runner = EngineRunner::new();
        setup(&mut runner, &preset);
        for seat in 0..3 {
            sit(&mut runner, seat);
        }
        let mut out = Vec::new();
        for seat in 0..3 {
            out.extend(act(&mut runner, seat, &PlayerAction::MulliganKeep));
        }
        out.extend(act(&mut runner, 0, &PlayerAction::Concede));
        out.extend(act(&mut runner, 1, &PlayerAction::Concede));
        out.into_iter()
            .find_map(|frame| match frame.msg {
                Some(v1::envelope::Msg::GameEnded(ended)) => Some(ended.reason),
                _ => None,
            })
            .expect("an ending")
    };
    assert_eq!(reason([20, 20, 20]), "Conceded");
    assert_eq!(reason([20, 0, 20]), "LastPlayerStanding");
}

#[test]
fn disconnect_and_explicit_leave_with_other_humans_do_not_end_participation() {
    let mut runner = table();
    assert!(ended(&detach(&mut runner, 0)).is_empty());
    assert!(ended(&attach(&mut runner, 0)).is_empty());
    assert!(ended(&leave(&mut runner, 0)).is_empty());
    assert!(!runner.session().unwrap().has_left(PlayerId::new(0)));
    assert!(!runner.ended);
}

fn two_humans_and_house() -> EngineRunner {
    let mut preset = two_humans(0);
    preset.seats.push(duel(0).seats[1].clone());
    let mut runner = EngineRunner::new().with_pump_budget(1);
    setup(&mut runner, &preset);
    sit_both(&mut runner);
    runner
}

#[test]
fn the_last_human_conceding_releases_a_previous_leaver_held_by_the_house() {
    let mut runner = two_humans_and_house();
    assert!(ended(&leave(&mut runner, 0)).is_empty());
    assert!(matches!(
        runner.session().unwrap().seat_kind(PlayerId::new(0)),
        Some(SeatKind::StandIn(_))
    ));
    let out = act(&mut runner, 1, &PlayerAction::Concede);
    assert_eq!(ended(&out), [0, 1]);
    assert!(runner.session().unwrap().has_left(PlayerId::new(1)));
    assert!(!runner.session().unwrap().has_left(PlayerId::new(0)));
    assert!(!runner.ended, "the house may still finish its game");
    assert!(ended(&runner.ending()).is_empty(), "reported only once");
}

#[test]
fn a_disconnected_remaining_human_keeps_the_previous_leavers_participation() {
    let mut runner = two_humans_and_house();
    assert!(ended(&leave(&mut runner, 0)).is_empty());
    assert!(ended(&detach(&mut runner, 1)).is_empty());
    assert!(ended(&runner.ending()).is_empty());
    assert!(!runner.session().unwrap().has_left(PlayerId::new(1)));
}

#[test]
fn a_client_cannot_claim_its_participation_ended() {
    let mut runner = table();
    let forged = Envelope {
        msg: Some(v1::envelope::Msg::SeatParticipationEnded(
            v1::SeatParticipationEnded {
                seats: vec![0, 1, 2],
            },
        )),
    };
    let out = runner.handle(
        Envelope {
            msg: Some(v1::envelope::Msg::SeatFrame(v1::SeatFrame {
                seat: 0,
                envelope: prost::Message::encode_to_vec(&forged).into(),
            })),
        },
        &[],
    );
    assert!(ended(&out).is_empty());
    assert!(!runner.session().unwrap().has_left(PlayerId::new(0)));
}

// ------------------------------------------- the house alone at a table

/// A person in chair 0, then `seats` more chairs: `expert` houses, but chair 1
/// where `bridge` is a seat bridge's (a socket's chair no account sits in).
/// Hosted as an engine hosts a table, the house giving at most `remainder`
/// answers alone; the gateway says which chair an account sits in.
fn a_person_and_experts(slots: &std::path::Path, bridge: bool, remainder: u64) -> EngineRunner {
    use baylee_core::preset::{AIProfile, SeatController};
    let mut preset = duel(0);
    preset.seats.push(preset.seats[1].clone());
    for seat in &mut preset.seats[1..] {
        seat.controller = SeatController::Ai(AIProfile::EXPERT);
    }
    if bridge {
        preset.seats[1].controller = SeatController::Open;
    }
    let mut runner = EngineRunner::new()
        .with_foresight(Some(super::foresight::hosted(slots, &[])))
        .with_remainder_answers(remainder)
        // One house answer a slice, so the bound is read after each.
        .with_pump_budget(1);
    setup_accounts(&mut runner, &preset, vec![true, false, false]);
    if bridge {
        sit_both(&mut runner);
    } else {
        sit(&mut runner, 0);
    }
    runner
}

/// Pumps the house and has `seats` answer as the house would play them,
/// until `done` or none of them is asked.
fn playing(
    runner: &mut EngineRunner,
    seats: &[u32],
    done: impl Fn(&EngineRunner) -> bool,
) -> Vec<Envelope> {
    let mut out = Vec::new();
    for _ in 0..50_000 {
        while runner.needs_pump() {
            out.extend(runner.pump_slice(&[]));
        }
        if runner.ended || done(runner) {
            break;
        }
        let session = runner.session().expect("a game");
        // The seat plays as the house would play it: every answer one the
        // question takes, and a game that goes on as a person's would.
        let Some((seat, answer)) = seats.iter().find_map(|&seat| {
            session
                .house_action(PlayerId::new(seat as u8))
                .map(|answer| (seat, answer))
        }) else {
            break;
        };
        out.extend(act(runner, seat, &answer));
    }
    out
}

fn searched(runner: &EngineRunner) -> u64 {
    runner.session().expect("a game").foresight_stats().searched
}

/// How a game the engine sent `GameEnded` for ended, if it did.
fn game_ended(out: &[Envelope]) -> Option<String> {
    out.iter().find_map(|env| match &env.msg {
        Some(v1::envelope::Msg::GameEnded(ended)) => Some(ended.reason.clone()),
        _ => None,
    })
}

/// When the last person concedes, the gateway frees their account at once,
/// and the houses play the rest of the game out. They do it by their
/// heuristics: the house searches no more, so a game one account starts and
/// concedes holds none of the machine's search slots, however often it does
/// so. The houses finish the game, so its result and its record stand.
#[test]
fn the_house_searches_no_more_once_the_last_person_has_conceded() {
    let dir = crate::foresight::slots_dir();
    let mut runner = a_person_and_experts(dir.path(), false, crate::REMAINDER_ANSWERS);
    playing(&mut runner, &[0], |runner| searched(runner) > 2);
    let before = searched(&runner);
    assert!(before > 2, "the house searched while the person played");
    let decided = runner.session().expect("a game").decision_seq();
    let mut out = act(&mut runner, 0, &PlayerAction::Concede);
    assert_eq!(ended(&out), [0], "the person's account is free at once");
    out.extend(playing(&mut runner, &[0], |_| false));
    assert_eq!(
        searched(&runner),
        before,
        "a search after the last person conceded"
    );
    assert!(runner.ended, "the houses played the game out");
    let reason = game_ended(&out).expect("the game ended");
    assert_ne!(
        reason, "nobody is left",
        "the rules ended it, not the bound"
    );
    let alone = runner.session().expect("a game").decision_seq() - decided;
    assert!(alone < crate::REMAINDER_ANSWERS, "{alone} answers alone");
}

/// A seat bridge its host handed a chair to plays on when its host has
/// conceded, and its host is free to start another game; it is nobody's
/// own chair (`GameSetup.seat_accounts`), so the house does not search for
/// it, and its game is no house-only remainder either: it goes on.
#[test]
fn the_house_does_not_search_for_a_seat_bridge_whose_host_has_gone() {
    let dir = crate::foresight::slots_dir();
    let mut runner = a_person_and_experts(dir.path(), true, 5);
    playing(&mut runner, &[0, 1], |runner| {
        searched(runner) > 2 || runner.session().is_some_and(|s| s.state().turn.number > 8)
    });
    let before = searched(&runner);
    act(&mut runner, 0, &PlayerAction::Concede);
    let turn = runner.session().expect("a game").state().turn.number;
    playing(&mut runner, &[1], |runner| {
        runner
            .session()
            .is_some_and(|s| s.state().turn.number > turn + 4)
    });
    assert_eq!(
        searched(&runner),
        before,
        "a search for a seat bridge alone"
    );
    assert!(
        runner.ended || runner.session().expect("a game").state().turn.number > turn + 4,
        "the bridge's game went on past the house's bound of five answers"
    );
}

/// A game nobody answers over a socket any more that the houses do not
/// finish within their bound is closed as an admin closes one: no winners,
/// and the record ends where it stopped. Here the bound is five answers.
#[test]
fn a_house_only_remainder_is_closed_at_its_bound() {
    let dir = crate::foresight::slots_dir();
    let mut runner = a_person_and_experts(dir.path(), false, 5);
    playing(&mut runner, &[0], |runner| {
        runner.session().is_some_and(|s| s.state().turn.number > 2)
    });
    let mut out = act(&mut runner, 0, &PlayerAction::Concede);
    out.extend(playing(&mut runner, &[0], |_| false));
    assert!(runner.ended);
    assert_eq!(game_ended(&out).as_deref(), Some("nobody is left"));
    let last = out
        .iter()
        .filter_map(|env| match &env.msg {
            Some(v1::envelope::Msg::GameRecordChunk(chunk)) => Some(chunk.last),
            _ => None,
        })
        .next_back();
    assert_eq!(
        last,
        Some(true),
        "the record's last piece went before the end"
    );
}
