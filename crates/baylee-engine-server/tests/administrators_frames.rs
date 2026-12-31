//! What the hosted program itself sends an administrator who follows its game
//! unseen (`docs/protocol/watching.md` §"What the administrator sees"): the
//! real executable on a gateway's socket, not a driver mock.
use baylee_cards_pool as _;
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use baylee_view::AdministratorReader;
use futures_util::{SinkExt as _, StreamExt as _};
use prost::Message as _;
use std::{process::Stdio, time::Duration};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;

type Link = WebSocketStream<tokio::net::TcpStream>;

async fn say(link: &mut Link, msg: Msg) {
    let bytes = Envelope { msg: Some(msg) }.encode_to_vec();
    link.send(Message::Binary(bytes.into())).await.unwrap();
}

async fn hears(link: &mut Link) -> Msg {
    let next = link.next().await.unwrap().unwrap();
    Envelope::decode(next.into_data()).unwrap().msg.unwrap()
}

/// One unseen watcher arrives, who wants everything or what a spectator sees.
fn arrives(everything: bool) -> Msg {
    Msg::SpectatorsChanged(v1::SpectatorsChanged {
        count: 0,
        joined: false,
        unseen: 1,
        unseen_joined: true,
        unseen_everything: u32::from(everything),
    })
}

/// The hidden cards are sent when they are asked for and not before, behind what
/// the same step tells everybody else, in a message no other one is mistaken for.
#[tokio::test]
async fn the_program_sends_the_hidden_cards_when_it_is_asked_for_them() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    // Killed as it is dropped, however the test ends.
    let mut child = tokio::process::Command::new(env!("CARGO_BIN_EXE_baylee-engine-server"))
        .args([
            "--attach",
            &format!("ws://{address}/engine/ws"),
            "--game",
            "administrator-test",
        ])
        .env("BAYLEE_ENGINE_TOKEN", "synthetic-administrator-test-token")
        .env_remove("BAYLEE_AGENT_TOKEN")
        .env_remove(baylee_worker::REPORT_ENV)
        .env("BAYLEE_FORESIGHT", "off")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    tokio::time::timeout(Duration::from_secs(30), async {
        let (stream, _) = listener.accept().await.unwrap();
        let mut link = tokio_tungstenite::accept_async(stream).await.unwrap();
        let Msg::EngineHello(hello) = hears(&mut link).await else {
            panic!("the engine says who it is first")
        };
        let deck = baylee_cards::decks::house_deck("[deck:Worker]\n60 Forest\n").unwrap();
        let mut preset = baylee_cards::decks::preset_for_all(11, &[&deck, &deck]);
        preset.house_rules.loop_policy = baylee_engine_server::variant::default_loop_policy();
        for seat in &mut preset.seats {
            seat.controller = baylee_core::preset::SeatController::Open;
        }
        let setup = v1::GameSetup {
            execution: hello.execution,
            game_id: "administrator-test".into(),
            preset_json: serde_json::to_vec(&preset).unwrap(),
            seat_names: vec!["One".into(), "Two".into()],
            seat_accounts: vec![false, false],
            ..Default::default()
        };
        say(&mut link, Msg::GameSetup(setup)).await;

        // The answer to the flush comes behind whatever the arrival brought.
        say(&mut link, arrives(false)).await;
        let flush = v1::FlushRecord {
            nonce: 7,
            ..Default::default()
        };
        say(&mut link, Msg::FlushRecord(flush)).await;
        let mut public = 0;
        loop {
            match hears(&mut link).await {
                Msg::AdministratorFrame(_) => panic!("nobody asked for it"),
                Msg::SpectatorFrame(frame) => {
                    assert!(!baylee_protocol::is_administrator_table(&frame.envelope));
                    public += 1;
                }
                Msg::RecordFlushed(done) if done.nonce == 7 => break,
                _ => {}
            }
        }
        assert!(public > 0, "they are shown the public table");

        say(&mut link, arrives(true)).await;
        let mut again = 0;
        let hidden = loop {
            match hears(&mut link).await {
                Msg::AdministratorFrame(frame) => break frame.envelope,
                Msg::SpectatorFrame(_) => again += 1,
                _ => {}
            }
        };
        assert_eq!(again, public, "the public table is theirs first");
        assert!(baylee_protocol::is_administrator_table(&hidden));
        let Some(Msg::AdministratorTable(table)) = Envelope::decode(hidden).unwrap().msg else {
            panic!("not an administrator's table")
        };
        let mut reader = AdministratorReader::default();
        let view = reader.read(table.layout, &table.frame).unwrap().unwrap();
        for seat in &view.seats {
            assert_eq!(seat.hand.len() + seat.library.len(), 60);
        }
        assert_eq!(view.seats.len(), 2);
    })
    .await
    .expect("the program answers");
    child.kill().await.unwrap();
}
