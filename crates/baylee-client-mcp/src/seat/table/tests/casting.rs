//! A single MCP call through the table and a real rules session, without IPC.
use super::*;
use baylee_gamehost::Session;

const ME: PlayerId = PlayerId::new(0);

fn first_main(board: &[&str], spell: &str) -> Session {
    let mut preset = super::preset();
    preset.seats.truncate(2);
    preset.house_rules.starting_player = Some(ME.get());
    let template = preset.seats[0].deck[0];
    let entry = |name: &str| DeckEntry {
        card: baylee_cards::decks::by_name(name).unwrap(),
        ..template
    };
    preset.seats[0].starting_battlefield = board.iter().map(|name| entry(name)).collect();
    preset.seats[0].starting_hand = Some(vec![entry(spell)]);
    preset.seats[1].starting_hand = Some(Vec::new());
    let mut game = Session::new(&preset).unwrap();
    for _ in 0..64 {
        let seat = game.pending().asked().unwrap();
        let action = match game.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. }
                if seat == ME && game.observe_view(ME).phase == baylee_view::Phase::FirstMain =>
            {
                return game;
            }
            Pending::Priority { .. } => PlayerAction::PassPriority,
            other => panic!("unexpected opening decision: {other:?}"),
        };
        game.act(seat, action).unwrap();
    }
    panic!("the caster never received first main priority");
}

fn publish(game: &Session, generation: u64) -> ExternalEvent {
    let (choice, view) = game.view_for_with_context(ME).expect("caster is asked");
    ExternalEvent::State {
        seat: ME,
        generation,
        view: Box::new(view),
        decision: Some((game.decision_seq(), Box::new(choice))),
    }
}

fn approved_table() -> (Table, ipc::Id, Uuid) {
    let table = Table {
        hub: Arc::new(Hub::new(None)),
        lifetime: Arc::new(Lifetime {
            stop: Mutex::new(None),
        }),
    };
    let id = ipc::Id {
        table: table.hub.id,
        seat: ME.get(),
        generation: 1,
    };
    let instance = Uuid::now_v7();
    let mut binding = Binding::new(id, None, false);
    binding.approved = Some(instance);
    table.hub.state().bindings.insert(id.seat, binding);
    (table, id, instance)
}

async fn offer_cast(game: &Session, spell: &str) -> (Table, ipc::Id, Uuid, Submit) {
    let (table, id, instance) = approved_table();
    table.events([
        ExternalEvent::Static {
            seat: ME,
            generation: id.generation,
            statics: Box::new(game.game_static(ME)),
        },
        publish(game, id.generation),
    ]);
    let offer = table
        .hub
        .call(id, instance, Call::Next(Read::default()))
        .await;
    let pick = offer["text"]
        .as_str()
        .unwrap()
        .lines()
        .find(|line| line.contains(&format!("Cast {spell}")) && line.contains("(taps "))
        .unwrap_or_else(|| panic!("missing automatic payment option: {offer}"))
        .split_whitespace()
        .next()
        .unwrap();
    let submit: Submit = serde_json::from_value(json!({
        "decision_id": offer["decision_id"], "request_id": 1,
        "answer": {"pick": [pick]}, "wait_ms": 25_000,
    }))
    .unwrap();
    (table, id, instance, submit)
}

async fn cast(land: &str, spell: &str, targeted: bool) {
    let mut game = first_main(&[land, land], spell);
    let (table, id, instance, mut submit) = offer_cast(&game, spell).await;
    if targeted {
        submit.answer.then = Some(crate::seat::Then {
            targets: vec!["P2".into()],
        });
    }
    let answer = table.hub.call(id, instance, Call::Submit(submit.clone()));
    tokio::pin!(answer);
    let steps = if targeted { 4 } else { 3 };
    for step in 1..=steps {
        // Poll the same submission between authority decisions. An intermediate
        // priority window must neither finish it nor require a second pick.
        tokio::select! {
            biased;
            early = &mut answer => panic!("returned before step {step}: {early}"),
            () = tokio::task::yield_now() => {}
        }
        let commands = table.commands();
        let [
            Command::Submit {
                seat,
                generation,
                decision,
                request,
                action,
            },
        ] = commands.as_slice()
        else {
            panic!("expected exactly one command at step {step}: {commands:?}");
        };
        assert_eq!(
            (*seat, *generation, *decision),
            (ME, id.generation, game.decision_seq())
        );
        assert_eq!(matches!(action, PlayerAction::CastSpell { .. }), step == 3);
        let previous = publish(&game, id.generation);
        game.act(ME, action.clone()).unwrap();
        let receipt = ExternalEvent::Receipt {
            seat: ME,
            generation: id.generation,
            request: *request,
            status: ExternalStatus::Accepted,
        };
        let next = publish(&game, id.generation);
        if targeted {
            // Even a replay of the old offer before the receipt must not
            // overwrite the new one. Nor may a duplicate receipt tap twice.
            table.events([next, previous]);
            assert!(table.commands().is_empty());
            table.events([receipt.clone(), receipt]);
        } else {
            table.events([receipt, next]);
        }
    }
    let reply = timeout(Duration::from_secs(2), answer).await.unwrap();
    assert_eq!(reply["status"], "accepted", "{reply}");
    assert!(reply.get("effect").is_none());
    assert_eq!(reply["next"]["decision_id"], game.decision_seq());
    assert_eq!(reply["next"]["automatic_actions"], steps - 1);
    // A lost result does not play the same spell a second time.
    submit.wait_ms = 0;
    let retry = table.hub.call(id, instance, Call::Submit(submit)).await;
    assert_eq!(retry["status"], "accepted");
    assert!(table.commands().is_empty());
    let view = game.observe_view(ME);
    assert_eq!(view.stack.len(), 1);
    assert_eq!(view.stack[0].name, spell);
    if targeted {
        assert_eq!(
            view.stack[0].targets,
            [baylee_view::TargetRef::Player(PlayerId::new(1))]
        );
    }
    assert_eq!(
        view.battlefield
            .iter()
            .filter(|o| o.status.is_tapped())
            .count(),
        2
    );
}

#[tokio::test]
async fn one_pick_taps_two_forests_and_casts_before_returning_the_next_decision() {
    Box::pin(cast("Forest", "Grizzly Bears", false)).await;
}

#[tokio::test]
async fn one_pick_taps_casts_and_targets_even_when_the_offer_precedes_the_receipt() {
    Box::pin(cast("Mountain", "Lightning Strike", true)).await;
}

/// Pause the transport just after the first tap, before either frame is delivered.
async fn tapped_once() -> (Table, ipc::Id, Uuid, Submit, ExternalEvent, ExternalEvent) {
    let mut game = first_main(&["Forest", "Forest"], "Grizzly Bears");
    let (table, id, instance, mut pick) = offer_cast(&game, "Grizzly Bears").await;
    pick.wait_ms = 0;
    let (request, action) = {
        let mut state = table.hub.state();
        let binding = state.bindings.get_mut(&id.seat).unwrap();
        binding.rail = Some(WakeFilter::default());
        let command = binding.prepare(&pick).unwrap().unwrap();
        assert_eq!(binding.prepare(&pick), Ok(None));
        let mut different = pick.clone();
        different.request_id += 1;
        assert_eq!(binding.prepare(&different), Err("receipt_pending"));
        command
    };
    game.act(ME, action).unwrap();
    let receipt = ExternalEvent::Receipt {
        seat: ME,
        generation: id.generation,
        request,
        status: ExternalStatus::Accepted,
    };
    (
        table,
        id,
        instance,
        pick,
        receipt,
        publish(&game, id.generation),
    )
}

#[tokio::test]
async fn an_illegal_second_tap_ends_the_pick_and_reopens_the_current_decision() {
    let (table, id, instance, pick, receipt, next) = Box::pin(tapped_once()).await;
    table.events([next, receipt]);
    let Command::Submit {
        request, decision, ..
    } = table.take_command().unwrap()
    else {
        panic!("expected the second tap")
    };
    table.events([ExternalEvent::Receipt {
        seat: ME,
        generation: id.generation,
        request,
        status: ExternalStatus::Illegal,
    }]);
    let result = table.hub.call(id, instance, Call::Submit(pick)).await;
    assert_eq!(result["status"], "illegal");
    assert_eq!(result["effect"], "payment_interrupted");
    assert_eq!(result["next"]["decision_id"], decision);
    assert!(table.commands().is_empty());
}

#[tokio::test]
async fn a_step_change_cannot_carry_the_payment_or_pass_the_new_offer() {
    let (table, id, instance, pick, receipt, mut next) = Box::pin(tapped_once()).await;
    let ExternalEvent::State { view, .. } = &mut next else {
        unreachable!()
    };
    view.phase = baylee_view::Phase::SecondMain;
    table.events([receipt, next]);
    assert!(table.commands().is_empty());
    let result = table.hub.call(id, instance, Call::Submit(pick)).await;
    assert_eq!(result["effect"], "payment_interrupted");
    assert_eq!(result["next"]["status"], "decision");
    assert!(table.commands().is_empty());
}

#[tokio::test]
async fn terminal_before_the_first_receipt_can_still_acknowledge_the_tap() {
    use baylee_engine::win::{EndReason, GameResult};
    let (table, id, instance, pick, receipt, _) = Box::pin(tapped_once()).await;
    table.events([
        ExternalEvent::Terminal {
            seat: ME,
            generation: id.generation,
            result: GameResult {
                winner: None,
                reason: EndReason::Draw,
            },
        },
        receipt,
    ]);
    let result = table.hub.call(id, instance, Call::Submit(pick)).await;
    assert_eq!(result["status"], "accepted");
    assert_eq!(result["effect"], "payment_interrupted");
    assert_eq!(result["next"]["status"], "terminal");
    assert!(table.commands().is_empty());
}

#[tokio::test]
async fn terminal_cancels_an_unsent_second_tap_even_if_a_view_is_replayed() {
    use baylee_engine::win::{EndReason, GameResult};
    let (table, id, instance, pick, receipt, next) = Box::pin(tapped_once()).await;
    table.events([
        receipt,
        next.clone(),
        ExternalEvent::Terminal {
            seat: ME,
            generation: id.generation,
            result: GameResult {
                winner: None,
                reason: EndReason::Draw,
            },
        },
        next,
    ]);
    let result = table.hub.call(id, instance, Call::Submit(pick)).await;
    assert_eq!(result["status"], "outcome_unknown");
    assert_eq!(result["next"]["status"], "terminal");
    assert!(table.commands().is_empty());
}

#[tokio::test]
async fn choosing_a_sacrifice_resumes_the_payment_after_reconnecting() {
    let mut game = first_main(
        &["Forest", "Lazotep Quarry", "Grizzly Bears", "Zebra Unicorn"],
        "Lightning Strike",
    );
    let (table, id, instance, mut pick) = offer_cast(&game, "Lightning Strike").await;
    pick.answer.then = Some(crate::seat::Then {
        targets: vec!["P2".into()],
    });
    for call in 1..=2 {
        let submit = table.hub.call(id, instance, Call::Submit(pick.clone()));
        tokio::pin!(submit);
        let reply = timeout(Duration::from_secs(2), async {
            loop {
                tokio::select! {
                    biased;
                    reply = &mut submit => break reply,
                    () = tokio::task::yield_now() => {}
                }
                let Some(Command::Submit {
                    request, action, ..
                }) = table.take_command()
                else {
                    continue;
                };
                game.act(ME, action).unwrap();
                table.events([
                    ExternalEvent::Receipt {
                        seat: ME,
                        generation: id.generation,
                        request,
                        status: ExternalStatus::Accepted,
                    },
                    publish(&game, id.generation),
                ]);
            }
        })
        .await
        .unwrap();
        assert_eq!(reply["status"], "accepted", "{reply}");
        if call == 1 {
            assert_eq!(reply["effect"], "payment_choice");
            let Pending::ChooseCards { options, .. } = game.pending() else {
                panic!("expected the sacrifice");
            };
            assert_eq!(options.len(), 2);
            table.withdraw_offer(id.seat, None);
            table.events([publish(&game, id.generation)]);
            let again = table
                .hub
                .call(id, instance, Call::Next(Read::default()))
                .await;
            assert!(again["text"].as_str().unwrap().contains("are under way"));
            pick = serde_json::from_value(json!({
                "decision_id":again["decision_id"], "request_id":2,
                "answer":{"pick":[format!("#{}",options[0].slot())]}, "wait_ms":25_000,
            }))
            .unwrap();
        }
    }
    let view = game.observe_view(ME);
    assert_eq!(view.stack[0].name, "Lightning Strike");
    assert_eq!(
        view.stack[0].targets,
        [baylee_view::TargetRef::Player(PlayerId::new(1))]
    );
}
