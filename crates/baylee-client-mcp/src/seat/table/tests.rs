use super::*;
use baylee_cards_pool as _;
use baylee_engine::choice::Pending;
use baylee_seat::WakeFilter;
use rmcp::{ServiceExt, model::CallToolRequestParams};
use tokio::time::{sleep, timeout};

mod agent_deck;
mod casting;

/// The log of a seat in which the third player has revealed `name`.
fn revealed(name: &str) -> baylee_view::LogTail {
    let event = baylee_view::LogEvent::Revealed {
        player: PlayerId::new(2),
        cards: vec![baylee_view::LogObject::Known {
            id: baylee_core::ids::ObjectId::new(900, 0),
            card: None,
            token: None,
            name: name.into(),
        }],
        reveal_context: baylee_view::LogReveal::default(),
    };
    baylee_view::LogTail {
        from: 0,
        entries: vec![baylee_view::LogEntry {
            turn: 1,
            phase: None,
            step: None,
            repeat: 1,
            at: 0,
            event,
        }],
    }
}

#[test]
fn agent_pool_accepts_implemented_and_generated_together() {
    use baylee_cards::dsl::Coverage;
    let example = |coverage| {
        baylee_cards::all()
            .find_map(|card| {
                let face = card.faces.first()?;
                (card.coverage == coverage
                    && baylee_cards::decks::by_name(face.name) == Some(card.index))
                .then_some(face.name)
            })
            .expect("a resolvable card in this coverage")
    };
    let first = example(Coverage::Implemented);
    let second = example(Coverage::Generated);
    let deck = setup::parse_deck(super::super::setup_tools::Import {
        document: format!("1 {first}\n1 {second}"),
        name: Some("Two statuses".into()),
    })
    .unwrap();
    assert_eq!(deck.list.main.len(), 2);
}

#[test]
fn named_decks_keep_their_commander_and_count_sideboard_and_leader_once() {
    let read = |lands: usize| {
        setup::parse_deck(super::super::setup_tools::Import {
            document: format!(
                "Commander\n1 Ezuri, Renegade Leader\n\nDeck\n{lands} Forest\nSideboard\n1 Island"
            ),
            name: Some("Waldläufer".into()),
        })
    };
    let deck = read(248).unwrap();
    assert_eq!(deck.name, "Waldläufer");
    assert_eq!(deck.list.name, deck.name);
    assert_eq!(deck.cards, ["248 Forest"]);
    assert_eq!(deck.commanders, ["Ezuri, Renegade Leader"]);
    assert_eq!(deck.sideboard, ["1 Island"]);
    assert!(read(249).unwrap_err().contains("250"));
}

fn test_chair(table: &Table, seat: u8, reports: bool) -> (ipc::Id, super::super::Seat) {
    let mut state = table.hub.state();
    state.generation += 1;
    let id = ipc::Id {
        table: table.hub.id,
        seat,
        generation: state.generation,
    };
    let key = ipc::secret().unwrap();
    let client = ipc::Client::for_test(id, &key);
    state
        .bindings
        .insert(seat, Binding::new(id, Some(key), reports));
    (id, super::super::Seat(client))
}

fn setup() -> baylee_gamehost::Session {
    baylee_gamehost::Session::new(&preset()).unwrap()
}

fn preset() -> baylee_core::preset::GamePreset {
    use baylee_core::{
        card_metadata::{DeckChoices, RulesMetadata},
        ids::PrintRef,
        preset::*,
    };
    let island = baylee_cards::by_oracle_id("b2c6aa39-2d2a-459c-a555-fb48ba993373")
        .unwrap()
        .index;
    let chair = SeatSpec {
        controller: SeatController::Open,
        capabilities: SeatCapabilities::default(),
        deck: vec![
            DeckEntry {
                card: island,
                print: PrintRef::new(0),
                rule_print: None,
                choices: DeckChoices::default()
            };
            60
        ],
        sideboard: vec![],
        commanders: vec![],
        starting_life: None,
        starting_hand: None,
        starting_battlefield: vec![],
        emblems: vec![],
        team: None,
    };
    GamePreset {
        rules: RulesMetadata::default(),
        format: FormatId::Freeform,
        seed: 11,
        house_rules: HouseRules::default(),
        modifiers: vec![],
        prints: vec![PrintInfo {
            scryfall_id: Uuid::nil(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }],
        seats: vec![chair.clone(), chair.clone(), chair.clone(), chair],
    }
}

fn args(value: Value) -> serde_json::Map<String, Value> {
    let Value::Object(args) = value else {
        panic!("tool arguments must be an object");
    };
    args
}

#[test]
fn seat_submit_accepts_a_voluntary_concession_once_for_the_current_decision() {
    let game = setup();
    let seat = PlayerId::new(1);
    let id = ipc::Id {
        table: Uuid::now_v7(),
        seat: seat.get(),
        generation: 1,
    };
    let mut binding = Binding::new(id, Some(ipc::secret().unwrap()), false);
    binding.statics = Some(Box::new(game.game_static(seat)));
    let (choice, view) = game.view_for(seat).unwrap();
    binding.observe(Box::new(view), Some((20, Box::new(choice))));
    let offer = binding.reply(&Read::default(), None, None).unwrap();
    let mut submit: Submit = serde_json::from_value(json!({
        "decision_id": 19, "request_id": 1,
        "answer": {"concede": "No path to a win or draw remains."}
    }))
    .unwrap();
    assert_eq!(binding.prepare(&submit), Err("stale"));
    submit.decision_id = offer["decision_id"].as_u64().unwrap();
    assert!(matches!(
        binding.prepare(&submit),
        Ok(Some((_, PlayerAction::Concede)))
    ));
    assert_eq!(binding.prepare(&submit), Ok(None));
}

#[test]
fn standing_pass_is_opt_in_and_scoped_to_the_current_offer() {
    let game = setup();
    let seat = PlayerId::new(1);
    let id = ipc::Id {
        table: Uuid::now_v7(),
        seat: seat.get(),
        generation: 1,
    };
    let mut binding = Binding::new(id, Some(ipc::secret().unwrap()), false);
    binding.statics = Some(Box::new(game.game_static(seat)));
    let (mulligan, mut view) = game.view_for(seat).unwrap();
    view.turn = 1;
    view.phase = baylee_view::Phase::FirstMain;
    view.step = baylee_view::Step::Main;
    view.decision_player = Some(seat);
    let priority = Pending::Priority {
        player: seat,
        legal: Box::new(baylee_engine::choice::LegalActions {
            can_pass: true,
            ..Default::default()
        }),
    };
    binding.observe(Box::new(view.clone()), Some((1, Box::new(priority))));
    assert!(binding.standing().is_none());
    binding.rail = Some(WakeFilter::default());
    assert!(matches!(
        binding.standing(),
        Some(Command::Submit {
            decision: 1,
            request: 1,
            action: PlayerAction::PassPriority,
            ..
        })
    ));
    assert!(binding.standing().is_none());
    binding.received(1, ExternalStatus::Accepted);
    binding.observe(Box::new(view), Some((2, Box::new(mulligan))));
    assert!(binding.standing().is_none());
    assert_eq!(
        binding.reply(&Read::default(), None, None).unwrap()["decision_id"],
        2
    );
}

#[tokio::test]
async fn one_instance_cannot_be_approved_for_two_chairs() {
    let table = Table::open(None).unwrap();
    let (first, _) = test_chair(&table, 1, false);
    let (other, _) = test_chair(&table, 2, false);
    let instance = Uuid::now_v7();
    let options = Ready::default();
    let waiting = table.hub.ready(first, instance, &options);
    tokio::pin!(waiting);
    tokio::select! {
        _ = &mut waiting => panic!("the first chair was not awaiting approval"),
        () = sleep(Duration::from_millis(5)) => {}
    }
    assert_eq!(table.pairing(1).unwrap().pending_request, Some(instance));
    assert_eq!(
        table.hub.ready(other, instance, &options).await["status"],
        "instance_already_in_another_seat"
    );
    assert!(table.approve(1, instance));
    assert!(
        !table.pairing(1).unwrap().ready,
        "host approval is not acknowledgement"
    );
    assert_eq!(waiting.await["status"], "ready");
    assert!(table.pairing(1).unwrap().ready);
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // keeps the table scenario in play order
async fn paired_tools_wait_for_their_own_decision_and_submit_once() {
    use baylee_core::mcp::{Mode, Table as Rules};
    use baylee_core::preset::{RoomSetup, TableFormat};

    let output = tempfile::tempdir().unwrap();
    let table = Table::open(Some(output.path().to_owned())).unwrap();
    let (id, tool_server) = test_chair(&table, 1, true);
    let (_other_id, _other_tool_server) = test_chair(&table, 2, false);
    let (left, right) = tokio::io::duplex(128 * 1024);
    let server = tokio::spawn(async move {
        crate::Server(tool_server)
            .serve(tokio::io::split(left))
            .await
            .unwrap()
            .waiting()
            .await
            .unwrap();
    });
    let tools = ().serve(tokio::io::split(right)).await.unwrap();
    let list = tools.list_all_tools().await.unwrap();
    assert_eq!(list.len(), 11);
    assert!(list.iter().any(|tool| tool.name == "seat_deck_set"));
    assert!(list.iter().all(|tool| !tool.name.starts_with("dev_")));

    {
        let call = |name, value| {
            let request = CallToolRequestParams::new(name).with_arguments(args(value));
            async {
                let response = tools.call_tool(request).await.unwrap();
                let text = response.content[0].as_text().unwrap();
                serde_json::from_str::<Value>(&text.text).unwrap()
            }
        };
        let waiting = call("seat_ready", json!({"setup_only":true}));
        tokio::pin!(waiting);
        tokio::select! {
            _ = &mut waiting => panic!("readiness returned before approval"),
            () = sleep(Duration::from_millis(20)) => {}
        }
        let pending = timeout(Duration::from_secs(2), async {
            loop {
                if let Some(request) = table.pairing(1).unwrap().pending_request {
                    break request;
                }
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        assert!(!table.approve(1, Uuid::now_v7()));
        assert!(table.approve(1, pending));
        assert_eq!(waiting.await["status"], "configuring");
        assert!(!table.pairing(1).unwrap().ready);
        assert_eq!(
            call("seat_deck_set", json!({"document":"60 Island"})).await["status"],
            "waiting"
        );
        table.publish_setup(
            id.seat,
            Rules {
                online: false,
                waiting: true,
                preset: RoomSetup {
                    starting_life: 25,
                    free_mulligans: 2,
                    ..RoomSetup::default()
                },
                format_policy: TableFormat::Host,
                mode: Mode::Duel,
                deck_format: None,
                engine_format: None,
                decision_secs: None,
                reconnect_secs: None,
                ban_list: None,
                admitted_formats: Vec::new(),
                deck_rules_strict: false,
                seats: vec![],
            },
            None,
            false,
        );
        assert_eq!(
            call("seat_ready", json!({})).await["status"],
            "deck_required"
        );
        let params = call("seat_setup", json!({})).await;
        assert_eq!(params["table"]["preset"]["starting_life"], 25);
        assert_eq!(params["table"]["preset"]["free_mulligans"], 2);
        let imported = call(
            "seat_deck_import",
            json!({"document":"60 Forest", "name":"Canopy"}),
        )
        .await;
        assert_eq!(imported["status"], "imported");
        let (selected, ()) = tokio::join!(
            call("seat_deck_select", json!({"deck_id": imported["deck_id"]})),
            async {
                timeout(Duration::from_secs(2), async {
                    loop {
                        if let Some(request) = table.take_setup(id.seat) {
                            assert!(matches!(&request.edit, setup::Edit::Deck(deck) if deck.name == "Canopy"));
                            table.finish_setup(request, Ok(()));
                            break;
                        }
                        sleep(Duration::from_millis(5)).await;
                    }
                }).await.unwrap();
            }
        );
        assert_eq!(selected["status"], "updated");
        assert_eq!(selected["deck"], "Canopy");
        for invalid in [
            json!({"document":"1000000 Island"}),
            json!({"name":"\n", "document":"60 Island"}),
            json!({"name":"Broken", "document":"2 Baylee Nonexistent Card"}),
        ] {
            assert_eq!(
                call("seat_deck_set", invalid).await["status"],
                "invalid_deck"
            );
        }
        let offer = json!({"document":"23 Island\n37 Forest", "name":"Hain am See"});
        for accepted in [false, true] {
            let (response, ()) = tokio::join!(call("seat_deck_set", offer.clone()), async {
                timeout(Duration::from_secs(2), async {
                    loop {
                        if let Some(request) = table.take_setup(id.seat) {
                            let setup::Edit::Deck(deck) = &request.edit else {
                                panic!("expected deck")
                            };
                            assert_eq!(deck.name, "Hain am See");
                            assert_eq!(deck.list.name, deck.name);
                            assert_eq!(deck.cards, ["23 Island", "37 Forest"]);
                            table.finish_setup(
                                request,
                                accepted.then_some(()).ok_or("blocked".into()),
                            );
                            break;
                        }
                        sleep(Duration::from_millis(5)).await;
                    }
                })
                .await
                .unwrap();
            });
            let view = call("seat_setup", json!({})).await;
            assert_eq!(view["imported_decks"].as_array().unwrap().len(), 1);
            assert_eq!(view["setup_pending"], false);
            if accepted {
                assert_eq!(response["status"], "updated");
                assert_eq!(response["deck"], "Hain am See");
                assert_eq!(view["deck"], "Hain am See");
            } else {
                assert_eq!(response["status"], "setup_refused");
                assert_eq!(view["deck"], "Canopy");
            }
        }
        assert!(!table.pairing(id.seat).unwrap().ready);
        assert_eq!(call("seat_ready", json!({})).await["status"], "ready");
        assert_eq!(
            call("seat_ready", json!({"setup_only":true})).await["status"],
            "configuring"
        );
        assert!(!table.pairing(1).unwrap().ready);
        assert_eq!(call("seat_ready", json!({})).await["status"], "ready");
        assert_eq!(
            call("seat_next", json!({"wait_ms":5})).await["status"],
            "waiting"
        );

        let game = setup();
        let seat = PlayerId::new(id.seat);
        let statics = game.game_static(seat);
        let (choice, view) = game.view_for(seat).unwrap();
        let next = call("seat_next", json!({"wait_ms":1000,"full":true}));
        tokio::pin!(next);
        let other = PlayerId::new(2);
        let (other_choice, other_view) = game.view_for(other).unwrap();
        table.events([ExternalEvent::State {
            seat: other,
            generation: 2,
            view: Box::new(other_view),
            decision: Some((19, Box::new(other_choice))),
        }]);
        tokio::select! {
            _ = &mut next => panic!("another seat's offer woke this agent"),
            () = sleep(Duration::from_millis(15)) => {}
        }
        table.events([
            ExternalEvent::Static {
                seat,
                generation: id.generation,
                statics: Box::new(statics),
            },
            ExternalEvent::Log {
                seat,
                generation: id.generation,
                tail: revealed("Grizzly Bears"),
            },
            ExternalEvent::State {
                seat,
                generation: id.generation,
                view: Box::new(view),
                decision: Some((20, Box::new(choice))),
            },
        ]);
        let answer = next.await;
        assert_eq!(answer["decision_id"], 20);
        // A card another seat reveals and takes into its hand is in no view.
        assert!(answer["text"].as_str().unwrap().contains("Grizzly Bears"));
        assert!(answer["text"].as_str().unwrap().contains("Keep"));

        let submit = call(
            "seat_submit",
            json!({"decision_id":20,"request_id":1,"answer":{"pick":["keep"]}}),
        );
        tokio::pin!(submit);
        let command = timeout(Duration::from_secs(2), async {
        loop {
            tokio::select! {
                reply = &mut submit => panic!("submission finished before authority saw it: {reply}"),
                () = sleep(Duration::from_millis(5)) => {}
            }
            if let Some(command) = table.commands().pop() { break command; }
        }
    }).await.unwrap();
        assert!(matches!(
            command,
            Command::Submit {
                decision: 20,
                request: 1,
                ..
            }
        ));
        table.events([ExternalEvent::Receipt {
            seat,
            generation: id.generation,
            request: 1,
            status: ExternalStatus::Accepted,
        }]);
        assert_eq!(submit.await["status"], "accepted");
        assert_eq!(
            call(
                "seat_submit",
                json!({"decision_id":20,"request_id":1,"answer":{"pick":["keep"]}})
            )
            .await["status"],
            "accepted"
        );
        assert!(table.commands().is_empty());

        assert_eq!(
        call(
            "report_bug",
            json!({"decision_id":19,"request_id":1,"observed":"unexpected","expected":"different"})
        )
        .await["status"],
        "unknown_evidence"
    );
        let report = json!({"decision_id":20,"request_id":1,"observed":"test observation","expected":"expected outcome"});
        let receipt = call("report_bug", report.clone()).await;
        assert_eq!(receipt["status"], "saved_locally");
        assert_eq!(
            call("report_bug", report).await["report_id"],
            receipt["report_id"]
        );
        assert_eq!(std::fs::read_dir(output.path()).unwrap().count(), 1);
        table.revoke(1);
        let refused = tools
            .call_tool(CallToolRequestParams::new("seat_next"))
            .await
            .unwrap();
        assert_eq!(refused.is_error, Some(true));
    }

    tools.cancel().await.unwrap();
    server.await.unwrap();
}

/// `seat_stops` reads the stops (none while the rail is off), sets them as
/// the table's three-way toggles, turning the rail on, names what it could
/// not place, and refuses a list longer than any rail; `seat_ready`
/// without `priority_rail` keeps them, and `false` turns them off.
#[tokio::test]
async fn seat_stops_reads_sets_and_survives_ready() {
    let stops =
        |value: Value| -> crate::seat::StopsInput { serde_json::from_value(value).unwrap() };
    let table = Table::open(None).unwrap();
    let (id, _) = test_chair(&table, 1, false);
    let call = |value: Value| {
        let mut state = table.hub.state();
        state.bindings.get_mut(&1).unwrap().stops(&stops(value))
    };

    let read = call(json!({}));
    assert_eq!(read["status"], "ok");
    assert_eq!(read["priority_rail"], false);
    assert!(read["stops"].is_null());

    let set = call(json!({
        "mine": ["main1", "main2", "nap"],
        "theirs": ["attackers"],
        "hard": {"theirs": ["end_step", "untap"]}
    }));
    assert_eq!(set["status"], "ok", "{set}");
    assert_eq!(set["priority_rail"], true);
    let kept = json!({
        "mine": ["main1", "main2"],
        "theirs": ["attackers", "end_step"],
        "hard": {"mine": [], "theirs": ["end_step"]}
    });
    assert_eq!(set["stops"], kept);
    assert_eq!(set["ignored"], json!(["nap", "untap"]));
    assert!(serde_json::from_value::<crate::seat::StopsInput>(json!({"bogus": []})).is_err());

    let long = vec!["main1"; 25];
    assert_eq!(call(json!({ "mine": long }))["status"], "too_many_stops");
    assert_eq!(
        call(json!({}))["stops"],
        kept,
        "a refused set changes nothing"
    );

    let instance = Uuid::now_v7();
    let keep = Ready::default();
    let waiting = table.hub.ready(id, instance, &keep);
    tokio::pin!(waiting);
    tokio::select! {
        _ = &mut waiting => panic!("the chair was not awaiting approval"),
        () = sleep(Duration::from_millis(5)) => {}
    }
    assert!(table.approve(1, instance));
    let ready = waiting.await;
    assert_eq!(ready["status"], "ready", "{ready}");
    assert_eq!(ready["priority_rail"], true);
    assert_eq!(ready["stops"], kept, "seat_ready keeps the stops");

    let off = Ready {
        priority_rail: Some(false),
        ..Ready::default()
    };
    let ready = table.hub.ready(id, instance, &off).await;
    assert_eq!(ready["priority_rail"], false);
    assert!(ready["stops"].is_null());
}

/// A Ranked seat's model is heard by the runner alone: that it plays, what
/// it would tell a model after it, and the fault it noticed, each with the
/// turn and the question it belongs to. Nothing is written here.
#[cfg(feature = "hosted-http")]
#[tokio::test]
async fn a_ranked_seat_tells_its_runner_what_the_model_noticed() {
    use baylee_seat::ranked::mcp::Event;
    static SAID: std::sync::Mutex<Vec<Value>> = std::sync::Mutex::new(Vec::new());
    fn say(event: &Event) {
        SAID.lock()
            .unwrap()
            .push(serde_json::to_value(event).unwrap());
    }
    let (table, binding) = Table::hosted(1, Some(ReportDestination::Runner(Runner::new(say))));
    let game = setup();
    let seat = PlayerId::new(1);
    let (choice, view) = game.view_for(seat).unwrap();
    let turn = view.turn;
    table.events([
        ExternalEvent::Static {
            seat,
            generation: 1,
            statics: Box::new(game.game_static(seat)),
        },
        ExternalEvent::State {
            seat,
            generation: 1,
            view: Box::new(view),
            decision: Some((20, Box::new(choice))),
        },
    ]);
    for full in [true, false] {
        let read = Read {
            full,
            ..Read::default()
        };
        let next = table.call_hosted(binding, Call::Next(read)).await;
        assert_eq!(next["decision_id"], 20, "{next}");
    }
    let report = |request: u64| {
        Call::Report(
            serde_json::from_value(json!({
                "decision_id": 20, "request_id": request, "kind": "not_offered",
                "cards": ["Island"], "observed": "no choice", "expected": "a choice",
                "rule": "103.5",
            }))
            .unwrap(),
        )
    };
    let receipt = table.call_hosted(binding, report(1)).await;
    assert_eq!(receipt["status"], "reported", "{receipt}");
    // The same call again is no second report.
    table.call_hosted(binding, report(1)).await;
    let submit = Submit {
        decision_id: 20,
        request_id: 1,
        answer: serde_json::from_value(json!({"pick": ["keep"]})).unwrap(),
        wait_ms: 0,
        note: Some(format!("  keep\nthis {}", "x".repeat(400))),
    };
    let _ = timeout(
        Duration::from_millis(50),
        table.call_hosted(binding, Call::Submit(submit)),
    )
    .await;
    let said = SAID.lock().unwrap();
    assert_eq!(said[0], json!({"event": "playing", "turn": turn}));
    assert_eq!(said[1]["event"], "fault");
    assert_eq!(said[1]["claim"]["turn"], turn);
    assert_eq!(said[1]["claim"]["kind"], "not_offered");
    assert!(!said[1]["claim"]["question"].as_str().unwrap().is_empty());
    assert_eq!(said[2]["event"], "note");
    let note = said[2]["text"].as_str().unwrap();
    assert!(note.starts_with("keep this x") && note.chars().count() == 300);
    assert_eq!(said.len(), 3, "{said:?}");
}
