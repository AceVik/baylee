//! Independently check the pre-action inputs exposed to diagnostics.
use super::*;
use crate::features11::{encode_candidates11, encode_state11};
use std::cell::RefCell;

fn digest(value: &impl Serialize) -> String {
    crate::failure_terminal::sha(&serde_json::to_vec(value).unwrap())
}

#[test]
fn inspecting_forced_inputs_preserves_every_emitted_frame_and_target() {
    let (record, _) = net_game();
    let (baseline, reference) = value_only_frames(&record, None).unwrap();
    let mut frames = baseline.into_iter();
    let forced = RefCell::new(BTreeSet::new());
    let emitted = RefCell::new(BTreeSet::new());
    let observed = stream_game4_asking(
        &record,
        17,
        true,
        None,
        None,
        None,
        false,
        11,
        None,
        TeamHands::Private,
        Asks4 {
            value_only: true,
            probe: Some(&|p| {
                assert!(emitted.borrow_mut().insert(p.decision_seq));
            }),
            forced_probe: Some(&|p| {
                assert_eq!(p.seat, p.view.seat.get());
                assert!(p.view.shared_hands.iter().all(|hand| hand.public));
                assert!(forced.borrow_mut().insert(p.decision_seq));
            }),
            ..Asks4::default()
        },
        |step| {
            let expected = frames.next().expect("probe introduced a frame");
            // Compare the entire serialized frame including the target, plus
            // the conversion-only metadata omitted from that representation.
            assert_eq!(digest(&expected), digest(&step));
            assert_eq!(expected.seat_input, step.seat_input);
            assert_eq!(expected.record_input_n, step.record_input_n);
            assert_eq!(expected.cand_classes, step.cand_classes);
            assert!(expected.search_root.is_none() && step.search_root.is_none());
            Ok(())
        },
    )
    .unwrap();
    assert!(frames.next().is_none(), "probe dropped a frame");
    let (forced, emitted) = (forced.into_inner(), emitted.into_inner());
    assert!(!forced.is_empty() && !emitted.is_empty());
    assert!(forced.is_disjoint(&emitted));
    assert_eq!(observed.coverage.counts, reference.coverage.counts);
    assert_eq!(observed.unencoded_decisions, reference.unencoded_decisions);
    assert_eq!(observed.steps, reference.steps);
    assert_eq!(observed.replay_check, ReplayCheck::Exact);
}

#[test]
fn probe_matches_private_e11_views_before_the_answer() {
    let (record, sidecar) = net_game();
    let actual = RefCell::new(Vec::new());
    let check = probe_decisions4(&record, 17, Some(&sidecar), TeamHands::Private, &|p| {
        assert_eq!(p.view.seat.get(), p.seat);
        assert!(p.view.shared_hands.iter().all(|hand| hand.public));
        actual.borrow_mut().push((
            p.input_n,
            p.decision_seq,
            digest(&(p.view, p.pending, p.state, p.cands)),
        ));
    })
    .unwrap();
    assert_eq!(check, ReplayCheck::Exact);
    let mut actual = actual.into_inner().into_iter().peekable();
    assert!(actual.peek().is_some());

    let mut lines = record
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice::<Line>(line).unwrap());
    let Some(Line::Header { preset, .. }) = lines.next() else {
        panic!("no header");
    };
    let mut session = Session::new(&preset).unwrap();
    let teams: Vec<_> = preset.seats.iter().map(|s| s.team).collect();
    let mut history: Vec<_> = (0..teams.len())
        .map(|i| {
            let seat = PlayerId::new(u8::try_from(i).unwrap());
            assert!(session.take_over(seat));
            SeatKnowledge4::from_preset(&preset, seat)
        })
        .collect();
    for line in lines {
        let Line::Input {
            n, seat, action, ..
        } = line
        else {
            continue;
        };
        let actor = PlayerId::new(seat);
        if !action.is_automation_setting() {
            let (pending, view) = session.view_for_with_context(actor).unwrap();
            for (i, memory) in history.iter_mut().enumerate() {
                let player = PlayerId::new(u8::try_from(i).unwrap());
                if player == actor {
                    memory.observe(&view);
                } else {
                    memory.observe(&session.observe_view_with_context(player));
                }
            }
            // Only labelled decisions are emitted. Forced answers still
            // advance both the seat memories and the session clock.
            if actual.peek().is_some_and(|row| row.0 == n) {
                let (_, seq, hash) = actual.next().unwrap();
                assert_eq!(seq, session.decision_seq());
                let state = encode_state11(
                    &view,
                    Some(&pending),
                    Some(&history[usize::from(seat)]),
                    &teams,
                );
                let menu = encode_candidates11(&state, &view, &pending);
                assert_eq!(hash, digest(&(&view, &pending, &state, &menu)), "input {n}");
            }
        }
        session.act(actor, action).unwrap();
    }
    assert!(actual.next().is_none(), "unmatched or out-of-order probe");
}
