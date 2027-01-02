//! Two seated clients and their visitors. Only Central's wire peer knows
//! the people behind the ranked seats.
use super::*;
use crate::{e2e_ranked, stub_central};
use baylee_protocol::v1::envelope::Msg;
use std::time::{Duration, Instant};

async fn duel(gw: &common::Gateway, stub: &stub_central::Stub) -> (String, Socket, Socket) {
    tokio::time::timeout(Duration::from_secs(40), async {
        while stub.ranked_capacity() == 0 {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("ranked engine capacity");
    let reg =
        baylee_cards::ranked::registration("standard", &["60 Forest".into()], &[], &[]).unwrap();
    let id = stub.reserve_ranked([1, 2], [reg.digest; 2]);
    let chairs = [1, 2].map(|key| stub.game_bearer(gw.port, key, id));
    let path = format!("/ranked/{id}/play");
    let body = r#"{"format":"standard","cards":["60 Forest"],"sideboard":[],"commanders":[]}"#;
    let claim = |seat: usize| http(gw.port, "POST", &path, Some(&chairs[seat]), body);
    assert_eq!(claim(0).0, 202);
    let (status, b) = claim(1);
    assert_eq!(status, 200);
    let (status, a) = claim(0);
    assert_eq!(status, 200);
    let game = json_field(&a, "game_id").to_owned();
    let mut first = common::dial_seat(gw.port, &game, json_field(&a, "seat_token")).await;
    let mut second = common::dial_seat(gw.port, &game, json_field(&b, "seat_token")).await;
    e2e_ranked::ready_and_asked(&mut first, &mut second).await;
    (game, first, second)
}

async fn answer(seat: &mut Socket, viewer: &Account) {
    let asked = wait_for(seat, "a question", |d| matches!(d, Down::WatchAsk { .. })).await;
    let Down::WatchAsk { request, tag, .. } = asked else {
        unreachable!()
    };
    assert_eq!(tag, viewer.tag);
    send_up(
        seat,
        &Up::WatchAnswer {
            request,
            allow: true,
        },
    )
    .await;
}

struct Visit<'a> {
    port: u16,
    game: &'a str,
    player: &'a Account,
}

impl Visit<'_> {
    fn sharing(&self, allow: bool) {
        let body = serde_json::json!({"share_table":true,"friend_watch":allow,
            "whispers_from":"friends","requests_open":true});
        let (status, _) = http(
            self.port,
            "PUT",
            "/social/settings",
            Some(&self.player.session),
            &body.to_string(),
        );
        assert_eq!(status, 204);
    }

    async fn ticket(&self, viewer: &Account) -> (u16, String) {
        let body =
            serde_json::json!({"socket":"friend_watch","game":self.game,"tag":self.player.tag});
        let (port, session) = (self.port, viewer.session.clone());
        tokio::task::spawn_blocking(move || ask_ticket(port, &session, &body.to_string()))
            .await
            .unwrap()
    }

    async fn enter(&self, viewer: &Account, seat: &mut Socket) -> Socket {
        let ((status, body), ()) = tokio::join!(self.ticket(viewer), answer(seat, viewer));
        assert_eq!(status, 200);
        let path = baylee_protocol::watch_socket_path(self.game, json_field(&body, "ticket"));
        let url = format!("ws://127.0.0.1:{}{path}&everything=true", self.port);
        let (socket, ()) = tokio::join!(dial(&url), answer(seat, viewer));
        let mut watcher = socket.expect("named admission");
        wait_for(seat, "visitor", |d| {
            matches!(d, Down::Watching { game, tag } if game == self.game && tag == &viewer.tag)
        })
        .await;
        let mut whole = false;
        while let Some(msg) = common::next_msg(&mut watcher).await {
            match msg {
                Msg::GameStatic(_) | Msg::Spectators(_) => {}
                Msg::StateDelta(delta) => {
                    if !delta.view_frame.is_empty() {
                        let view = baylee_view::ViewFrame::whole(&delta.view_frame).unwrap();
                        assert!(view.hand.is_empty() && view.looking_at.is_empty());
                        assert!(view.seats.iter().all(|s| s.hand_count > 0));
                        whole = true;
                    }
                }
                Msg::Curtain(_) if whole => return watcher,
                _ => panic!("expected only a public snapshot"),
            }
        }
        panic!("no snapshot")
    }
}

async fn count(seat: &mut Socket, n: u32) {
    while let Some(msg) = common::next_msg(seat).await {
        if matches!(msg, Msg::Spectators(s) if s.count == n) {
            return;
        }
    }
    panic!("seat closed before count {n}")
}

async fn run(watched: bool) -> String {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let label = if watched {
        "ranked_watch"
    } else {
        "ranked_alone"
    };
    let (gw, _settings) = stub_central::gateway(&stub, label);
    let port = gw.port;
    stub.knows(2);
    let [player, viewer, stranger, blocked, blocks] = [1, 3, 4, 5, 6].map(|key| {
        signed_in(
            port,
            stub_central::linked_as(&gw, &stub, key, 0x4a00 + u32::from(key)),
        )
    });
    let _agent = common::ranked::provision(&gw).await;
    let (mut seat, _) = open(port, &player, &device(port, &player, 31)).await;
    let (game, mut first, mut second) = duel(&gw, &stub).await;
    if !watched {
        e2e_ranked::concede(&mut first).await;
        return settled(&gw, &stub, &viewer).await;
    }
    stub.ranked_contacts(vec![(1, 3), (1, 5), (1, 6)], vec![(2, 5), (6, 2)]);
    let visit = Visit {
        port,
        game: &game,
        player: &player,
    };
    visit.sharing(true);
    send_up(
        &mut seat,
        &Up::WatchOffer {
            game: game.clone(),
            previous: None,
        },
    )
    .await;
    wait_for(&mut seat, "ranked offer", |d| {
        matches!(d, Down::WatchOffer { name, seats: 2, .. } if wire::ranked_format(name) == Some("standard"))
    })
    .await;
    let public = |id: &str| {
        let body = serde_json::json!({"socket":"watch","game":id});
        ask_ticket(port, &viewer.session, &body.to_string())
    };
    let missing = public(&uuid::Uuid::now_v7().to_string());
    assert_eq!(missing.0, 404);
    assert_eq!(public(&game), missing);

    let mut watching = visit.enter(&viewer, &mut seat).await;
    tokio::join!(count(&mut first, 1), count(&mut second, 1));
    crate::e2e_social_table::spectator_has_no_table(port, &viewer.session, &game).await;
    let start = Instant::now();
    let refused = async |who: &Account| {
        let reply = visit.ticket(who).await;
        assert!(start.elapsed() >= Duration::from_secs(5));
        reply
    };
    let (a, b, c) = tokio::join!(refused(&stranger), refused(&blocked), refused(&blocks));
    assert_eq!(a.0, 403);
    assert_eq!(a, b);
    assert_eq!(a, c);
    visit.sharing(false);
    tokio::time::timeout(Duration::from_secs(3), ends(&mut watching))
        .await
        .unwrap();
    tokio::join!(count(&mut first, 0), count(&mut second, 0));
    visit.sharing(true);
    let mut flooding = visit.enter(&viewer, &mut seat).await;
    for _ in 0..1024 {
        if flooding
            .send(Message::Binary(bytes::Bytes::new()))
            .await
            .is_err()
        {
            break;
        }
    }
    ends(&mut flooding).await;
    let mut back = visit.enter(&viewer, &mut seat).await;
    let _unread = visit.enter(&viewer, &mut seat).await;
    tokio::join!(count(&mut first, 2), count(&mut second, 2));
    e2e_ranked::concede(&mut first).await;
    public_result(&mut back).await;
    settled(&gw, &stub, &viewer).await
}

async fn public_result(back: &mut Socket) {
    let mut finished = false;
    while let Some(msg) = common::next_msg(back).await {
        match msg {
            Msg::ChoiceRequest(request) => {
                let pending = baylee_core::wire::decode(&request.pending).unwrap();
                let baylee_engine::choice::Pending::GameOver(result) = pending else {
                    panic!("a visitor has no decision");
                };
                assert!(
                    result
                        .winner
                        .unwrap()
                        .includes(baylee_core::ids::PlayerId::new(1), None)
                );
                finished = true;
            }
            Msg::AdministratorTable(_) => panic!("private frame"),
            _ => {}
        }
    }
    assert!(finished);
}

async fn settled(gw: &common::Gateway, stub: &stub_central::Stub, viewer: &Account) -> String {
    while stub.ranked_result().is_none()
        || gw.scalar("SELECT count(*) FROM ranked_run") != 0
        || gw.scalar("SELECT count(*) FROM game_record WHERE complete") != 1
    {
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    assert_eq!(
        stub.ranked_result(),
        Some((central_api::ranked::Outcome::SecondWins, 2))
    );
    assert_eq!(
        crate::e2e_replays::list(gw.port, &viewer.session, "")["total"],
        0
    );
    assert_eq!(gw.scalar("SELECT count(*) FROM player_replay"), 1);
    // Each run has its own game id. Compare every other column.
    gw.text("SELECT (to_jsonb(p) - 'game_id')::text FROM player_replay p")
}

#[tokio::test(flavor = "multi_thread")]
async fn ranked_friend_watch_uses_only_the_named_visit_and_settles() {
    let play = |watched| tokio::time::timeout(Duration::from_secs(100), Box::pin(run(watched)));
    let alone = play(false).await.unwrap();
    assert_eq!(play(true).await.unwrap(), alone);
}
