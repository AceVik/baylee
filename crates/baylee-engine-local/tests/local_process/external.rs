use super::{Owned, command, preset};
use baylee_core::{ids::PlayerId, preset::LoopPolicy};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_local_host::ProcessHost;
use baylee_local_link::{
    HostMessage,
    external::{ExternalEvent, ExternalSeat, ExternalStatus},
};
use std::time::{Duration, Instant};

fn events(host: &mut ProcessHost) -> (Vec<HostMessage>, Vec<ExternalEvent>) {
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut messages = Vec::new();
    let mut events = Vec::new();
    loop {
        let (human, external) = host.poll_with_external();
        assert!(
            !human
                .iter()
                .any(|m| matches!(m, HostMessage::Failed(_) | HostMessage::Interrupted))
        );
        messages.extend(human);
        events.extend(external);
        if !host.busy() {
            return (messages, events);
        }
        assert!(Instant::now() < deadline, "external worker did not settle");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn submit(
    host: &mut ProcessHost,
    binding: ExternalSeat,
    anchor: u64,
    request: u64,
    action: PlayerAction,
) -> ExternalStatus {
    host.submit_external(binding.seat, binding.generation, anchor, request, action)
        .unwrap();
    let (_, external) = events(host);
    external
        .into_iter()
        .find_map(|event| match event {
            ExternalEvent::Receipt {
                seat,
                generation,
                request: echoed,
                status,
            } if seat == binding.seat && generation == binding.generation && echoed == request => {
                Some(status)
            }
            _ => None,
        })
        .expect("worker receipt")
}

fn private_mulligan_anchors(host: &mut ProcessHost, bindings: &[ExternalSeat; 3]) -> [u64; 3] {
    let (human, external) = events(host);
    let human_view = human
        .iter()
        .find_map(|m| match m {
            HostMessage::View(view, _) => Some(view),
            _ => None,
        })
        .unwrap();
    let mut cards: Vec<_> = human_view.hand.iter().map(|card| card.id).collect();
    assert!(!cards.is_empty());
    let (pairs, remainder) = external.as_chunks::<2>();
    assert!(remainder.is_empty());
    assert_eq!(pairs.len(), bindings.len());
    std::array::from_fn(|i| {
        let binding = bindings[i];
        let [
            ExternalEvent::Static {
                seat: roster,
                statics,
                ..
            },
            ExternalEvent::State {
                seat,
                generation,
                view,
                decision: Some((anchor, question)),
            },
        ] = &pairs[i]
        else {
            panic!("expected opening roster, view and decision")
        };
        assert_eq!(
            (*roster, statics.your_seat, *seat, view.seat, *generation),
            (
                binding.seat,
                binding.seat,
                binding.seat,
                binding.seat,
                binding.generation
            )
        );
        assert!(matches!(**question, Pending::Mulligan { player, .. } if player == *seat));
        assert!(view.controlled_hands.is_empty() && view.shared_hands.is_empty());
        assert_eq!(view.hand.len(), human_view.hand.len());
        for card in &view.hand {
            assert!(!cards.contains(&card.id));
            cards.push(card.id);
        }
        *anchor
    })
}

#[test]
fn private_seats_keep_distinct_hands_mulligans_receipts_and_generations() {
    use ExternalStatus::{Accepted, Conflict, Expired, Illegal, OutcomeUnknown, Stale};
    use PlayerAction::{MulliganKeep, MulliganTake, PassPriority};

    let mut preset = preset(LoopPolicy::Off);
    preset.seats.resize(4, preset.seats[0].clone());
    let bindings = [1, 2, 3].map(|i| ExternalSeat {
        seat: PlayerId::new(i),
        generation: u64::from(i),
    });
    let mut host = Owned(Some(
        ProcessHost::launch_with_external(
            command(),
            &preset,
            PlayerId::new(0),
            &["You", "First", "Second", "Third"],
            "fixture".into(),
            None,
            &bindings,
        )
        .unwrap(),
    ));
    let anchors = private_mulligan_anchors(&mut host, &bindings);
    let [one, two, three] = bindings;
    assert_eq!(submit(&mut host, one, anchors[0], 1, PassPriority), Illegal);
    assert_eq!(
        submit(&mut host, one, anchors[0], 2, MulliganKeep),
        Accepted
    );
    let record_after_move = host.record().len();
    assert_eq!(
        submit(&mut host, one, anchors[0], 2, MulliganKeep),
        Accepted
    );
    assert_eq!(
        submit(&mut host, one, anchors[0], 2, MulliganTake),
        Conflict
    );
    assert_eq!(submit(&mut host, one, anchors[0], 3, MulliganKeep), Stale);
    for request in 4..=36 {
        assert_eq!(
            submit(&mut host, one, anchors[0], request, MulliganKeep),
            Stale
        );
    }
    assert_eq!(
        submit(&mut host, one, anchors[0], 2, MulliganKeep),
        OutcomeUnknown
    );
    assert_eq!(host.record().len(), record_after_move);
    assert_eq!(
        submit(&mut host, two, anchors[1], 1, MulliganKeep),
        Accepted
    );
    host.replace_external(three.seat, three.generation, 4)
        .unwrap();
    let (_, rebound) = events(&mut host);
    assert!(
        matches!(rebound.as_slice(), [ExternalEvent::Static { generation: 4, .. }, ExternalEvent::State { generation: 4, decision: Some((id, _)), .. }] if *id == anchors[2])
    );
    assert_eq!(
        submit(&mut host, three, anchors[2], 1, MulliganKeep),
        Expired
    );
    let fresh = ExternalSeat {
        generation: 4,
        ..three
    };
    assert_eq!(
        submit(&mut host, fresh, anchors[2], 1, MulliganKeep),
        Accepted
    );
}

#[test]
fn private_seat_is_woken_for_priority_and_receives_the_terminal_result() {
    let preset = preset(LoopPolicy::Off);
    let renderer = PlayerId::new(0);
    let binding = ExternalSeat {
        seat: PlayerId::new(1),
        generation: 1,
    };
    let mut host = Owned(Some(
        ProcessHost::launch_with_external(
            command(),
            &preset,
            renderer,
            &["You", "Second"],
            "terminal".into(),
            None,
            &[binding],
        )
        .unwrap(),
    ));
    let (_, opening) = events(&mut host);
    let mulligan = opening
        .into_iter()
        .find_map(|e| match e {
            ExternalEvent::State {
                decision: Some((id, question)),
                ..
            } if matches!(*question, Pending::Mulligan { .. }) => Some(id),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        submit(&mut host, binding, mulligan, 1, PlayerAction::MulliganKeep),
        ExternalStatus::Accepted
    );
    host.submit(PlayerAction::MulliganKeep);
    let mut priority = None;
    for _ in 0..16 {
        let (human, external) = events(&mut host);
        priority = external.into_iter().find_map(|event| match event {
            ExternalEvent::State {
                seat,
                generation,
                view,
                decision: Some((id, question)),
            } if seat == binding.seat
                && generation == binding.generation
                && view.seat == seat
                && matches!(*question, Pending::Priority { player, .. } if player == seat) =>
            {
                Some(id)
            }
            _ => None,
        });
        if priority.is_some() {
            break;
        }
        let answer = human
            .iter()
            .rev()
            .find_map(|message| match message {
                HostMessage::Choice(question, _) => baylee_engine::choice::timeout_answer(question),
                _ => None,
            })
            .expect("the renderer owes the decision before priority passes");
        host.submit(answer);
    }
    let priority = priority.expect("worker offered priority to the paired seat");
    assert_ne!(priority, mulligan);
    assert_eq!(
        submit(&mut host, binding, priority, 2, PlayerAction::PassPriority),
        ExternalStatus::Accepted
    );
    host.submit(PlayerAction::Concede);
    let (human, external) = events(&mut host);
    let result = human
        .iter()
        .find_map(|message| match message {
            HostMessage::Choice(question, _) => match question.as_ref() {
                Pending::GameOver(result) => Some(*result),
                _ => None,
            },
            _ => None,
        })
        .expect("concession ended the game");
    assert!(external.iter().any(|e| matches!(e, ExternalEvent::Terminal { seat, generation:1, result: r } if *seat == binding.seat && *r == result)));
}

#[test]
fn external_assignment_refuses_duplicate_renderer_privileged_and_nonexistent_seats() {
    use baylee_local_link::external::validate;
    let mut preset = preset(LoopPolicy::Off);
    let renderer = PlayerId::new(0);
    let binding = ExternalSeat {
        seat: PlayerId::new(1),
        generation: 1,
    };
    assert!(validate(&preset, renderer, &[binding]).is_ok());
    assert!(validate(&preset, renderer, &[binding, binding]).is_err());
    for seat in [0, 2, 16] {
        assert!(
            validate(
                &preset,
                renderer,
                &[ExternalSeat {
                    seat: PlayerId::new(seat),
                    ..binding
                }]
            )
            .is_err()
        );
    }
    assert!(
        validate(
            &preset,
            renderer,
            &[ExternalSeat {
                generation: 0,
                ..binding
            }]
        )
        .is_err()
    );
    preset.seats[1].capabilities.see_hidden = true;
    assert!(validate(&preset, renderer, &[binding]).is_err());
    preset.seats[1].capabilities.see_hidden = false;
    preset.seats[1].capabilities.dev_commands = true;
    assert!(validate(&preset, renderer, &[binding]).is_err());
}
