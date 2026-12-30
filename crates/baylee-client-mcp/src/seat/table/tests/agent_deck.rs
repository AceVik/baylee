//! A synthetic provider behind the real adapter, seat projection and command queue.
use super::{
    Command, Duration, ExternalEvent, ExternalStatus, PlayerAction, Table, api, preset, setup,
    sleep, timeout,
};
use baylee_core::{
    mcp::{Mode, Table as Rules},
    preset::{RoomSetup, TableFormat},
};
use std::sync::mpsc;

fn rules(online: bool) -> Rules {
    Rules {
        online,
        waiting: true,
        preset: RoomSetup::default(),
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
    }
}

async fn wait<T>(mut read: impl FnMut() -> Option<T>) -> T {
    timeout(Duration::from_secs(5), async {
        loop {
            if let Some(value) = read() {
                return value;
            }
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("seat worker did not answer")
}

#[tokio::test]
async fn private_agent_replaces_the_default_only_after_authority_acceptance() {
    for accepted in [false, true] {
        let table = Table::open(None).unwrap();
        let agent = api::ApiAgent::new(|_| Ok(r#"{"name":"Cloud"}"#.into()))
            .with_deck("About\nName Local Canopy\n\nDeck\n60 Forest".into());
        table.pair_with_agent(1, false, Some(agent)).unwrap();
        table.publish_setup_with_lock(
            1,
            rules(true),
            Some("Host choice".into()),
            false,
            false,
            None,
        );
        confirm_profile(&table).await;
        let request = wait(|| table.take_setup(1)).await;
        assert!(table.owns_setup(&request));
        assert!(!table.pairing(1).unwrap().ready);
        let setup::Edit::Deck(deck) = &request.edit else {
            panic!("expected deck")
        };
        assert_eq!(deck.name, "Local Canopy");
        assert_eq!(deck.cards, ["60 Forest"]);
        table.finish_setup(request, accepted.then_some(()).ok_or("off list".into()));
        wait(|| {
            let pair = table.pairing(1).unwrap();
            (pair.ready || pair.api == Some(api::ApiStatus::Deck)).then_some(())
        })
        .await;
        let id = table.hub.state().bindings[&1].id;
        assert!(table.hub.key(id).is_none());
        assert_eq!(table.pairing(1).unwrap().ready, accepted);
        assert_eq!(
            table.hub.setup_view(id)["deck"],
            if accepted {
                "Local Canopy"
            } else {
                "Host choice"
            }
        );
        table.revoke(1);
        assert!(table.pairing(1).is_none());
        assert_eq!(table.hub.setup_view(id)["status"], "expired");
        table.close();
    }
}

#[tokio::test]
async fn private_agent_plays_host_deck_or_hands_over_on_bad_key() {
    for (online, auth_error) in [(false, false), (true, false), (true, true)] {
        let directory = tempfile::tempdir().unwrap();
        let table = Table::open(Some(directory.path().to_owned())).unwrap();
        let (send, received) = mpsc::channel();
        let agent = api::ApiAgent::new(move |text| {
            if text.starts_with("Seat setup") {
                assert!(!text.contains("Host Islands"));
                return Ok(
                    r#"{"name":"Cloud","document":"60 Mountain","deck_name":"Ignore"}"#.into(),
                );
            }
            send.send(text.to_owned()).unwrap();
            if auth_error {
                Err(api::ApiStatus::Authentication)
            } else {
                Ok(r#"{"pick":["keep"],"report":{"decision_id":999,"request_id":888,"observed":"test observation","expected":"test expectation"}}"#.into())
            }
        });
        table.pair_with_agent(1, true, Some(agent)).unwrap();
        assert!(!table.pairing(1).unwrap().ready);
        table.publish_setup(1, rules(online), Some("Host Islands".into()), false);
        confirm_profile(&table).await;
        wait(|| table.pairing(1).unwrap().ready.then_some(())).await;
        assert!(table.take_setup(1).is_none());
        assert!(received.try_recv().is_err());
        let [binding] = table.external().try_into().unwrap();
        let seat = binding.seat;
        let generation = binding.generation;
        table.configure_game(&preset());
        let game = setup();
        let (choice, view) = game.view_for(seat).unwrap();
        table.events([
            ExternalEvent::Static {
                seat,
                generation,
                statics: Box::new(game.game_static(seat)),
            },
            ExternalEvent::State {
                seat,
                generation,
                view: Box::new(view),
                decision: Some((20, Box::new(choice))),
            },
        ]);
        let command = wait(|| table.take_command()).await;
        assert!(received.try_recv().unwrap().contains("Keep"));
        let Command::Submit {
            seat: who,
            decision,
            action,
            request,
            ..
        } = command
        else {
            panic!("expected a move")
        };
        assert_eq!(who, seat);
        assert_eq!(decision, 20);
        if auth_error {
            assert_eq!(
                table.pairing(1).unwrap().api,
                Some(api::ApiStatus::Authentication)
            );
            assert!(matches!(
                action,
                PlayerAction::MulliganKeep | PlayerAction::MulliganTake
            ));
        } else {
            assert_eq!(table.pairing(1).unwrap().api, Some(api::ApiStatus::Active));
            assert!(matches!(action, PlayerAction::MulliganKeep));
            let path = wait(|| {
                directory
                    .path()
                    .read_dir()
                    .unwrap()
                    .flatten()
                    .map(|entry| entry.path())
                    .find(|p| p.extension().is_some_and(|ext| ext == "json"))
            })
            .await;
            let draft: serde_json::Value =
                serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            assert_eq!(draft["claim"]["decision_id"], 20);
            assert_eq!(draft["claim"]["request_id"], 1);
            assert_eq!(draft["claim"]["observed"], "test observation");
            assert_eq!(draft["untrusted"], true);
        }
        table.events([ExternalEvent::Receipt {
            seat,
            generation,
            request,
            status: ExternalStatus::Accepted,
        }]);
        assert!(received.try_recv().is_err());
        table.revoke(1);
        assert!(table.pairing(1).is_none());
        table.close();
    }
}

async fn confirm_profile(table: &Table) {
    let request = wait(|| table.take_setup(1)).await;
    let setup::Edit::Profile(profile) = &request.edit else {
        panic!("expected name")
    };
    assert_eq!(profile.name.as_deref(), Some("Cloud"));
    table.finish_setup(request, Ok(()));
}

#[tokio::test]
async fn agent_can_correct_its_own_list_but_cannot_replace_a_late_assignment() {
    let table = Table::open(None).unwrap();
    let agent = api::ApiAgent::new(|question| {
        if question.starts_with("Seat setup") {
            Ok(r#"{"name":"Cloud","deck_name":"Pines","document":"60 Forest"}"#.into())
        } else {
            assert!(question.contains("Pines"));
            Ok(r#"{"deck_name":"River","document":"60 Island"}"#.into())
        }
    });
    table.pair_with_agent(1, false, Some(agent)).unwrap();
    table.publish_setup(1, rules(false), None, false);
    confirm_profile(&table).await;
    let first = wait(|| table.take_setup(1)).await;
    table.finish_setup(first, Err("revise".into()));
    let revised = wait(|| table.take_setup(1)).await;
    assert!(matches!(&revised.edit, setup::Edit::Deck(d) if d.name == "River"));
    table.finish_setup(revised, Ok(()));
    wait(|| table.pairing(1).unwrap().ready.then_some(())).await;
    let id = table.hub.state().bindings[&1].id;
    assert_eq!(
        table.hub.setup_view(id)["own_deck"]["cards"][0],
        "60 Island"
    );
    let (selected, ()) = tokio::join!(table.hub.select_deck(id, "template:Victory"), async {
        let template = wait(|| table.take_setup(1)).await;
        assert!(matches!(&template.edit, setup::Edit::Deck(d) if d.name == "Victory"));
        table.publish_setup(1, rules(false), Some("River".into()), false);
        assert!(!table.owns_setup(&template));
        table.finish_setup(template, Ok(()));
    });
    assert_eq!(selected["status"], "deck_locked");
    let view = table.hub.setup_view(id);
    assert_eq!(view["deck_locked"], true);
    assert!(view["own_deck"].is_null());
    assert_eq!(view["deck"], "River");
    assert_eq!(
        table.hub.select_deck(id, "template:Victory").await["status"],
        "deck_locked"
    );
    let input = crate::seat::setup_tools::Import {
        document: "60 Mountain".into(),
        name: None,
    };
    assert_eq!(
        table.hub.set_deck(id, input.clone()).await["status"],
        "deck_locked"
    );
    assert_eq!(
        table.hub.import_deck(id, input).await["status"],
        "deck_locked"
    );
    table.close();
}
