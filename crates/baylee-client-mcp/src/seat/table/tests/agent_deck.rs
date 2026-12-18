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
        let agent = api::ApiAgent::new(|_| panic!("no model call during setup"))
            .with_deck("About\nName Local Canopy\n\nDeck\n60 Forest".into());
        table.pair_with_agent(1, false, Some(agent)).unwrap();
        table.publish_setup(1, rules(true), Some("Host choice".into()), false);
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
        let table = Table::open(None).unwrap();
        let (send, received) = mpsc::channel();
        let agent = api::ApiAgent::new(move |text| {
            send.send(text.to_owned()).unwrap();
            if auth_error {
                Err(api::ApiStatus::Authentication)
            } else {
                Ok(r#"{"pick":["keep"]}"#.into())
            }
        });
        table.pair_with_agent(1, false, Some(agent)).unwrap();
        table.publish_setup(1, rules(online), None, false);
        assert!(!table.pairing(1).unwrap().ready);
        table.publish_setup(1, rules(online), Some("Host Islands".into()), false);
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
