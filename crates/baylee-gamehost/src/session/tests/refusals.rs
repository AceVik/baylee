use super::*;

/// **A chair and whoever is answering for it are two different
/// questions, and there are three of them.** Each seat kind is a
/// different combination, which is the whole reason all four exist —
/// reading "does it answer over the wire" as "is it a human" in even one
/// place leaves a driven seat being played by the house AI it was taken
/// from, and reading "is it an AI chair" as "is the house answering"
/// renames a player's chair in the lobby thirty seconds after their
/// laptop shut.
///
/// The four rows are four distinct answers, which is asserted rather
/// than left to be read: two kinds agreeing on all three would be two
/// names for one seat.
#[test]
fn a_seat_is_read_three_ways_and_no_two_kinds_answer_alike() {
    let table = [
        // (kind, answers over a socket, is an AI chair, is away)
        (SeatKind::Human, true, false, false),
        (SeatKind::Ai(agent()), false, true, false),
        (SeatKind::Driven(agent()), true, true, false),
        (SeatKind::StandIn(agent()), false, false, true),
    ];
    let mut answers = Vec::new();
    for (kind, socket, ai_chair, away) in &table {
        assert_eq!(
            (
                kind.answers_over_socket(),
                kind.is_ai_chair(),
                kind.is_away()
            ),
            (*socket, *ai_chair, *away),
            "seat kind {}",
            kind_index(kind)
        );
        answers.push((*socket, *ai_chair, *away));
    }
    assert_eq!(
        table
            .iter()
            .map(|(k, ..)| kind_index(k))
            .collect::<Vec<_>>(),
        (0..4).collect::<Vec<_>>(),
        "the table is every kind exactly once, in declaration order"
    );
    answers.sort_unstable();
    answers.dedup();
    assert_eq!(answers.len(), 4, "two kinds are one seat under two names");
}

#[test]
fn issue_180_a_refused_non_priority_action_recovers() {
    let mut session = Session::new(&test_preset()).unwrap();
    let player = session.awaiting_seat().expect("opening mulligan");
    assert!(matches!(session.engine.pending(), Pending::Mulligan { .. }));
    let before = session.engine.snapshot_hash();
    assert!(session.apply_house_action(
        player,
        PlayerAction::PlayLand {
            card: baylee_core::ids::ObjectId::new(999_999, 0),
        }
    ));
    assert_ne!(session.engine.snapshot_hash(), before);
}

/// The accepted fallback is part of the fixed policy, but is not an alternative
/// a submitted record may choose when the original policy proposal was legal.
#[test]
fn frozen_replay_accepts_the_live_recovery_only_after_the_same_proposal_is_refused() {
    use crate::record::{self, Line};
    let preset = test_preset();
    let player = PlayerId::new(1);
    let refused = PlayerAction::PlayLand {
        card: ObjectId::new(999_999, 0),
    };
    let mut live = Session::new_recorded(&preset, record::this_build()).unwrap();
    #[cfg(feature = "simulation")]
    assert_eq!(live.direct_house_refusals(), 0);
    assert!(live.apply_house_action(player, refused.clone()));
    #[cfg(feature = "simulation")]
    assert_eq!(live.direct_house_refusals(), 1);
    let bytes = live.take_record();
    let accepted = record::lines_of(&bytes)
        .find_map(|line| match line.unwrap() {
            Line::Input { action, .. } => Some(action),
            _ => None,
        })
        .expect("accepted fallback recorded");
    assert_ne!(accepted, refused);
    let mut replay = Session::new(&preset).unwrap();
    assert!(
        replay
            .replay_house_proposal(player, refused, &accepted)
            .is_some()
    );
    assert_eq!(replay.snapshot_hash(), live.snapshot_hash());

    #[cfg(feature = "simulation")]
    {
        assert_eq!(replay.direct_house_refusals(), 1);
        let mut stand_in = Session::new(&preset).unwrap();
        let invalid = PlayerAction::PlayLand {
            card: ObjectId::new(999_999, 0),
        };
        let (replacement, _) = stand_in
            .accept_house_proposal(player, invalid, crate::record::Source::StandIn)
            .unwrap();
        assert_eq!(replacement, accepted);
        assert_eq!(stand_in.direct_house_refusals(), 0);
        assert_eq!(stand_in.house_refusals(), 1);
    }
    let mut forgery = Session::new(&preset).unwrap();
    assert!(
        forgery
            .replay_house_proposal(player, accepted, &PlayerAction::Concede)
            .is_none()
    );
    #[cfg(feature = "simulation")]
    assert_eq!(forgery.direct_house_refusals(), 0);
}

/// A house proposal the engine refuses leaves a record that replays.
///
/// r001's games 1581, 3288 and 3554: the house said yes to a Banishing
/// Stroke miracle with nothing to target, the engine refused it after
/// spending the offer and moving the game on, and the fallback's answer
/// to the question *after* went into the record in its place. The replay
/// stood at the miracle and was handed a pass.
///
/// A "yes" the payment cannot follow is taken now, and the cast reversed,
/// so the proposal here is one no question takes: a mode, handed to
/// Temporal Mastery's miracle offer. The engine turns it down, and the
/// answer that stands is the offer's own fallback, "no".
#[test]
fn a_refused_house_proposal_leaves_a_record_that_replays() {
    let mastery = baylee_cards::by_oracle_id("5c58b8e6-c572-461e-893e-a8c05f20ba17")
        .expect("Temporal Mastery is in the pool")
        .index;
    let mut preset = test_preset();
    preset.seats[0].controller = SeatController::Open;
    preset.seats[1].controller = SeatController::Open;
    for entry in &mut preset.seats[1].deck {
        entry.card = mastery;
    }
    let mastery_seat = PlayerId::new(1);
    let mut session =
        Session::new_recorded(&preset, crate::record::this_build()).expect("the table builds");
    session.tell_time(1_000);
    session.pump();
    let mut refusals = 0;
    for step in 0..300_u64 {
        let Some(seat) = session.awaiting_seat() else {
            break;
        };
        session.tell_time(1_000 + step);
        let miracle = matches!(
            session.engine.pending_for(seat),
            Some(Pending::YesNo {
                prompt: baylee_engine::choice::YesNoPrompt::Miracle { .. },
                ..
            })
        );
        if miracle && seat == mastery_seat && refusals < 2 {
            let before = session.engine.snapshot_hash();
            assert!(
                session
                    .engine
                    .apply(seat, PlayerAction::ChooseMode(0))
                    .is_err(),
                "a mode answered a yes-or-no question"
            );
            assert_eq!(session.engine.snapshot_hash(), before);
            session.apply_house_action(seat, PlayerAction::ChooseMode(0));
            session.pump();
            refusals += 1;
            continue;
        }
        let action = session
            .house_action(seat)
            .expect("a question has an answer");
        session
            .act(seat, action)
            .expect("the house's answer stands");
    }
    assert_eq!(refusals, 2, "the game never offered the miracle twice");
    let record = session.take_record();
    let declined = record
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .filter_map(|l| serde_json::from_slice::<crate::record::Line>(l).ok())
        .filter(|line| {
            matches!(
                line,
                crate::record::Line::Input {
                    seat: 1,
                    action: PlayerAction::YesNo(false),
                    ..
                }
            )
        })
        .count();
    assert!(
        declined >= 2,
        "the refused miracles were not answered with a no"
    );
    let replayed = crate::record::replay(&record).expect("the record replays");
    assert_eq!(replayed.engine.snapshot_hash(), session.snapshot_hash());
}

/// A refused house proposal is followed by the standing question's answer
/// that does nothing, not by the house asked again. A refusal leaves the
/// engine as it was, so the house asked again at its own refused proposal
/// would propose it once more, and the fallback's `expect` would end the
/// game (not shown here: no house proposal is known to be refused).
///
/// The seat here would play a land, and is handed a refused proposal at
/// that priority: the answer that stands is a pass, and the land stays in
/// hand. Asked again, the house played it.
#[test]
fn a_refused_house_proposal_is_followed_by_the_answer_that_does_nothing() {
    let mut preset = test_preset();
    preset.seats[0].controller = SeatController::Open;
    preset.seats[1].controller = SeatController::Open;
    let mut session =
        Session::new_recorded(&preset, crate::record::this_build()).expect("the table builds");
    session.tell_time(1_000);
    session.pump();
    for step in 0..300_u64 {
        let Some(seat) = session.awaiting_seat() else {
            break;
        };
        session.tell_time(1_000 + step);
        let action = session
            .house_action(seat)
            .expect("a question has an answer");
        if matches!(action, PlayerAction::PlayLand { .. }) {
            let hand =
                |session: &Session| session.state().zones.list(ZoneLocation::Hand(seat)).len();
            let before = hand(&session);
            assert_eq!(session.house_refusals(), 0);
            session.apply_house_action(seat, PlayerAction::ChooseMode(0));
            assert_eq!(session.house_refusals(), 1);
            assert_eq!(hand(&session), before, "the land stays in hand");
            let record = session.take_record();
            let last = record
                .split(|&b| b == b'\n')
                .filter(|l| !l.is_empty())
                .filter_map(|l| serde_json::from_slice::<crate::record::Line>(l).ok())
                .filter_map(|line| match line {
                    crate::record::Line::Input { action, .. } => Some(action),
                    _ => None,
                })
                .next_back();
            assert_eq!(last, Some(PlayerAction::PassPriority));
            return;
        }
        session
            .act(seat, action)
            .expect("the house's answer stands");
    }
    panic!("the house never played a land");
}

/// The house concedes for every chair it holds once nobody is left at the
/// table, one chair after the other, and the first concession of a duel
/// ends it (CR 104.2a). The second was then put to a game that was over:
/// the engine refused it, the seat was asked nothing, and the `expect`
/// after a refusal aborted the engine process (a hosted duel on
/// 22.10.2026, whose seat bridge had lost its connection and whose chair
/// the house held when its opponent left too).
#[test]
fn the_house_concedes_for_two_away_chairs_of_a_duel_once() {
    let mut preset = test_preset();
    preset.seats[1].controller = SeatController::Open;
    let mut session =
        Session::new_recorded(&preset, crate::record::this_build()).expect("the table builds");
    let _ = session.pump();
    let (first, second) = (PlayerId::new(0), PlayerId::new(1));
    assert!(session.stand_in(second), "the bridge's chair is held");
    assert!(session.stand_in(first), "and then its opponent's");
    assert!(session.concede_for_absent(first).is_some());
    assert!(
        matches!(session.pending(), Pending::GameOver(_)),
        "the first concession ended the duel"
    );
    assert!(
        session.concede_for_absent(second).is_none(),
        "a game that is over has nobody left to concede for"
    );
    assert!(!session.has_left(second), "the winner is still the winner");
    let record = session.take_record();
    let concessions: Vec<_> = record
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .filter_map(|l| serde_json::from_slice::<crate::record::Line>(l).ok())
        .filter_map(|line| match line {
            crate::record::Line::Input {
                seat,
                by,
                action: PlayerAction::Concede,
                ..
            } => Some((seat, by)),
            _ => None,
        })
        .collect();
    assert_eq!(
        concessions,
        [(0, crate::record::Source::StandIn)],
        "one concession, the house's, for the chair that left"
    );
    let replayed = crate::record::replay(&record).expect("the record replays");
    assert_eq!(replayed.engine.snapshot_hash(), session.snapshot_hash());
}

/// The fallback under that guard: a house answer for a seat that is asked
/// nothing is refused, and with no question standing there is nothing to
/// fall back to and nobody waiting. It is dropped, and the engine process
/// goes on with the game as it was.
#[test]
fn a_refused_answer_for_a_seat_asked_nothing_is_dropped() {
    let mut preset = test_preset();
    preset.seats[1].controller = SeatController::Open;
    let mut session =
        Session::new_recorded(&preset, crate::record::this_build()).expect("the table builds");
    let _ = session.pump();
    let (first, second) = (PlayerId::new(0), PlayerId::new(1));
    assert!(session.stand_in(first));
    assert!(session.concede_for_absent(first).is_some());
    assert!(matches!(session.pending(), Pending::GameOver(_)));
    let before = session.snapshot_hash();
    let _ = session.take_record();
    assert!(
        !session.apply_house_action(second, PlayerAction::Concede),
        "a refused answer to nothing moves nothing"
    );
    assert!(matches!(session.pending(), Pending::GameOver(_)));
    assert_eq!(session.snapshot_hash(), before);
    assert!(session.take_record().is_empty(), "and records nothing");
}
