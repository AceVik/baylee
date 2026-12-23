use super::*;
use baylee_gamehost::record::{Line, MindKind, Source};
use v1::ActionStatus::{Accepted, Conflict, Illegal, OutcomeUnknown, Stale};

fn submit(
    runner: &mut EngineRunner,
    seat: u8,
    decision_id: u64,
    request_id: u64,
    action: &PlayerAction,
) -> Vec<Envelope> {
    runner.handle(
        seat_frame(
            seat,
            &Envelope {
                msg: Some(v1::envelope::Msg::GuardedAction(v1::GuardedAction {
                    decision_id,
                    request_id,
                    action: baylee_core::wire::encode(action),
                })),
            },
        ),
        &[],
    )
}

fn receipt(out: &[Envelope], seat: u8, id: u64, status: v1::ActionStatus) {
    assert_eq!(
        frames(&out[..1]),
        vec![(
            u32::from(seat),
            v1::envelope::Msg::ActionReceipt(v1::ActionReceipt {
                request_id: id,
                status: status.into(),
            })
        )],
        "the seat gets its receipt before the views it caused"
    );
}

fn offer(out: &[Envelope], seat: u8) -> v1::ChoiceRequest {
    frames(out)
        .into_iter()
        .find_map(|(to, msg)| match msg {
            v1::envelope::Msg::ChoiceRequest(ask) if to == u32::from(seat) => Some(ask),
            _ => None,
        })
        .expect("question for this seat")
}

#[test]
fn simultaneous_mulligans_keep_their_own_decision_across_views_and_reconnect() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(0));
    sit(&mut runner, 0);
    let open = sit(&mut runner, 1);
    let before = offer(&open, 1);
    assert_eq!(before.decision_id, Some(0));
    assert_eq!(offer(&open, 0).decision_id, Some(0));
    let first = submit(&mut runner, 0, 0, 1, &PlayerAction::MulliganKeep);
    receipt(&first, 0, 1, Accepted);
    let again = offer(&first, 1);
    assert!(again.seq > before.seq);
    assert_eq!(again.decision_id, before.decision_id);
    detach(&mut runner, 0);
    attach(&mut runner, 0);
    let seq = runner.session().unwrap().decision_seq();
    let retry = submit(&mut runner, 0, 0, 1, &PlayerAction::MulliganKeep);
    receipt(&retry, 0, 1, Accepted);
    assert_eq!(retry.len(), 1);
    receipt(
        &submit(&mut runner, 0, 0, 1, &PlayerAction::Concede),
        0,
        1,
        Conflict,
    );
    receipt(
        &submit(&mut runner, 0, 0, 2, &PlayerAction::MulliganKeep),
        0,
        2,
        Stale,
    );
    receipt(
        &submit(&mut runner, 0, 0, 1, &PlayerAction::MulliganKeep),
        0,
        1,
        OutcomeUnknown,
    );
    assert_eq!(runner.session().unwrap().decision_seq(), seq);
    receipt(
        &submit(&mut runner, 1, 0, 1, &PlayerAction::MulliganKeep),
        1,
        1,
        Accepted,
    );
}

#[test]
fn an_mcp_seat_keeps_a_refused_offer_and_records_the_accepted_terminal_answer() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(0));
    sit_both(&mut runner);
    let declared = Envelope {
        msg: Some(v1::envelope::Msg::SeatMind(v1::SeatMind {
            kind: v1::seat_mind::Kind::Mcp.into(),
            ..Default::default()
        })),
    };
    assert!(runner.handle(seat_frame(0, &declared), &[]).is_empty());
    receipt(
        &submit(&mut runner, 0, 0, 1, &PlayerAction::PassPriority),
        0,
        1,
        Illegal,
    );
    assert_eq!(
        runner.session().unwrap().asked_at(PlayerId::new(0)),
        Some(0)
    );
    let end = submit(&mut runner, 0, 0, 2, &PlayerAction::Concede);
    receipt(&end, 0, 2, Accepted);
    assert_eq!(offer(&end, 0).decision_id, None);
    assert!(runner.finished());
    let record = super::record::unpacked(&super::record::pieces(&end));
    let lines: Vec<Line> = serde_json::Deserializer::from_slice(&record)
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap();
    let declaration = lines.iter().position(|line| {
        matches!(line,
        Line::DeclaredMind {seat: 0, mind, ..} if mind.kind == MindKind::Mcp)
    });
    let accepted = lines.iter().position(|line| {
        matches!(
            line,
            Line::Input {
                seat: 0,
                by: Source::Seat,
                action: PlayerAction::Concede,
                ..
            }
        )
    });
    assert!(declaration.unwrap() < accepted.unwrap());
    assert!(
        end.iter()
            .any(|e| matches!(e.msg, Some(v1::envelope::Msg::GameEnded(_))))
    );
}

#[test]
fn expired_seat_clock_rejects_a_late_answer_to_the_old_decision() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(60));
    sit_both(&mut runner);
    let clock = clock_of(&runner, 0).unwrap();
    runner.timeout(clock);
    let seq = runner.session().unwrap().decision_seq();
    receipt(
        &submit(&mut runner, 0, clock.seq, 1, &PlayerAction::Concede),
        0,
        1,
        Stale,
    );
    assert_eq!(runner.session().unwrap().decision_seq(), seq);
    assert!(!runner.finished());
}

#[test]
fn curtain_and_frozen_tables_refuse_a_guarded_move() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(0));
    assert!(submit(&mut runner, 0, 0, 1, &PlayerAction::Concede).is_empty());
    attach(&mut runner, 0);
    receipt(
        &submit(&mut runner, 0, 0, 1, &PlayerAction::Concede),
        0,
        1,
        Stale,
    );
    assert_eq!(runner.session().unwrap().decision_seq(), 0);
    let mut frozen = EngineRunner::new();
    setup(&mut frozen, &super::challenge::frozen());
    let open = sit(&mut frozen, 0);
    assert_eq!(offer(&open, 0).decision_id, None);
    let seq = frozen.session().unwrap().decision_seq();
    receipt(
        &submit(&mut frozen, 0, 0, 1, &PlayerAction::Concede),
        0,
        1,
        OutcomeUnknown,
    );
    assert_eq!(frozen.session().unwrap().decision_seq(), seq);
}

#[test]
fn single_host_ranked_anchors_and_acknowledges_answers() {
    let mut preset = two_humans(0);
    preset.house_rules.ranked_duel = true;
    let mut runner = EngineRunner::new();
    setup(&mut runner, &preset);
    sit(&mut runner, 0);
    let open = sit(&mut runner, 1);
    let decision = offer(&open, 0)
        .decision_id
        .expect("guarded Ranked decision");
    let first = submit(&mut runner, 0, decision, 1, &PlayerAction::MulliganKeep);
    receipt(&first, 0, 1, Accepted);
    let retry = submit(&mut runner, 0, decision, 1, &PlayerAction::MulliganKeep);
    receipt(&retry, 0, 1, Accepted);
    assert_eq!(retry.len(), 1);
    assert_eq!(offer(&first, 1).decision_id, offer(&open, 1).decision_id);
}
