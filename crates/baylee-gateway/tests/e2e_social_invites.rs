//! End-to-end tests for table invites (`docs/protocol/social.md` §"Friends
//! and chat"): a player at a table invites a friend to sit down at a waiting
//! room or to watch a running table, the invite stands in for the room's
//! password once, and both sockets are told how it ended.
//!
//! Real gateways with real rooms; an agent is attached only where a game is
//! to run, which a waiting room does not need.

#![allow(clippy::missing_docs_in_private_items)]

mod ranked;

use crate::common;

use baylee_protocol::social::{
    self as wire, Down, InviteAnswer, InviteKind, PresenceSet, Snapshot, Status, Up,
};
use common::{
    Socket, WAIT_BUDGET, ask_ticket, attach_agent, dial, http, json_field, login, spawn_gateway,
    spawn_gateway_with,
};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;

/// An account as the tests drive it: its session, its tag and its handle.
struct Account {
    session: String,
    tag: String,
    handle: String,
}

fn json(body: &str) -> serde_json::Value {
    serde_json::from_str(body).unwrap_or_else(|e| panic!("not json ({e}): {body}"))
}

fn account(port: u16, name: &str) -> Account {
    signed_in(port, login(port, name, name))
}

fn signed_in(port: u16, session: String) -> Account {
    let (status, me) = http(port, "GET", "/me", Some(&session), "");
    assert_eq!(status, 200, "{me}");
    let me = json(&me);
    Account {
        session,
        tag: me["tag"].as_str().expect("a tag").to_owned(),
        handle: me["handle"].as_str().expect("a handle").to_owned(),
    }
}

fn befriend(port: u16, a: &Account, b: &Account) {
    let body = serde_json::json!({ "handle": b.handle }).to_string();
    let (status, answer) = http(
        port,
        "POST",
        "/social/friends/requests",
        Some(&a.session),
        &body,
    );
    assert_eq!(status, 201, "{answer}");
    let path = format!("/social/friends/requests/{}/accept", a.tag);
    let (status, answer) = http(port, "POST", &path, Some(&b.session), "");
    assert_eq!(status, 204, "{answer}");
}

fn device(port: u16, who: &Account, seed: u64) -> String {
    let (_, public) = baylee_seal::testkit::registered(&who.tag, seed);
    let body = serde_json::to_string(&wire::DeviceRegistration {
        ik: baylee_seal::b64::url::encode(&public.ik),
        dk: baylee_seal::b64::url::encode(&public.dk),
        dsig: baylee_seal::b64::url::encode(&public.dsig),
        label: "macOS".into(),
    })
    .expect("a registration");
    let (status, answer) = http(port, "POST", "/social/devices", Some(&who.session), &body);
    assert_eq!(status, 201, "register a device: {answer}");
    public.id
}

async fn send_up(ws: &mut Socket, up: &Up) {
    let text = serde_json::to_string(up).expect("a frame");
    ws.send(Message::Text(text.into())).await.expect("send");
}

/// Reads frames until one satisfies `want`, skipping the rest.
async fn wait_for(ws: &mut Socket, what: &str, want: impl Fn(&Down) -> bool) -> Down {
    let mut seen: Vec<String> = Vec::new();
    let found = tokio::time::timeout(WAIT_BUDGET, async {
        loop {
            match ws.next().await {
                Some(Ok(Message::Text(text))) => {
                    let down: Down = serde_json::from_str(&text)
                        .unwrap_or_else(|e| panic!("not a frame ({e}): {text}"));
                    if want(&down) {
                        return down;
                    }
                    seen.push(text.to_string());
                }
                Some(Ok(Message::Close(frame))) => {
                    panic!("closed ({frame:?}) while waiting for {what}; saw {seen:?}")
                }
                Some(Ok(_)) => {}
                Some(Err(e)) => panic!("errored ({e}) while waiting for {what}; saw {seen:?}"),
                None => panic!("ended while waiting for {what}; saw {seen:?}"),
            }
        }
    })
    .await;
    found.unwrap_or_else(|_| panic!("no {what} within {WAIT_BUDGET:?}"))
}

/// Opens the social socket of `who` as `device` and reads through the
/// welcome and the snapshot.
async fn open(port: u16, who: &Account, device: &str) -> (Socket, Snapshot) {
    let (status, body) = ask_ticket(port, &who.session, r#"{"socket":"social"}"#);
    assert_eq!(status, 200, "a social ticket: {body}");
    let url = format!(
        "ws://127.0.0.1:{port}{}",
        wire::social_socket_path(json_field(&body, "ticket"))
    );
    let mut ws = dial(&url).await.expect("the social socket opens");
    let hello = Up::Hello {
        device: device.to_owned(),
        presence: PresenceSet {
            status: Status::Online,
            activity: None,
        },
    };
    send_up(&mut ws, &hello).await;
    wait_for(&mut ws, "welcome", |d| matches!(d, Down::Welcome { .. })).await;
    let Down::Snapshot(snapshot) =
        wait_for(&mut ws, "snapshot", |d| matches!(d, Down::Snapshot(_))).await
    else {
        unreachable!("waited for a snapshot")
    };
    (ws, snapshot)
}

/// The invite `id` as the invitee's socket is sent it.
async fn invite_frame(ws: &mut Socket, id: &str) -> wire::TableInvite {
    let want = id.to_owned();
    let Down::Invite(invite) = wait_for(
        ws,
        "the invite",
        move |d| matches!(d, Down::Invite(i) if i.id == want),
    )
    .await
    else {
        unreachable!("waited for an invite")
    };
    invite
}

/// How invite `id` ended, as a socket is told.
async fn invite_gone(ws: &mut Socket, id: &str) -> Option<InviteAnswer> {
    let want = id.to_owned();
    let Down::InviteGone { answer, .. } = wait_for(
        ws,
        "the invite to end",
        move |d| matches!(d, Down::InviteGone { id, .. } if *id == want),
    )
    .await
    else {
        unreachable!("waited for an invite to end")
    };
    answer
}

/// A waiting room of `seats` chairs `host` opens, with `password` unless it
/// is empty. Its id.
fn room(port: u16, host: &Account, seats: u8, password: &str) -> String {
    let body = serde_json::json!({
        "seats": seats, "name": "Kitchen", "password": password
    })
    .to_string();
    let (status, answer) = http(port, "POST", "/lobby/games", Some(&host.session), &body);
    assert_eq!(status, 200, "a waiting room: {answer}");
    json_field(&answer, "game_id").to_owned()
}

/// A game `host` plays against the house, already running.
fn running_table(port: u16, host: &Account, spectators: bool) -> String {
    let deck = r#"{"name":"d","cards":["40 Forest","20 Swamp"]}"#;
    let (status, answer) = http(port, "POST", "/decks", Some(&host.session), deck);
    assert_eq!(status, 200, "a deck: {answer}");
    let body = serde_json::json!({
        "deck_id": json_field(&answer, "deck_id"),
        "mode": "ai",
        "allow_spectators": spectators,
    })
    .to_string();
    let (status, answer) = http(port, "POST", "/lobby/games", Some(&host.session), &body);
    assert_eq!(status, 200, "a game against the house: {answer}");
    json_field(&answer, "game_id").to_owned()
}

fn join(port: u16, game: &str, who: &Account, extra: &serde_json::Value) -> (u16, String) {
    http(
        port,
        "POST",
        &format!("/lobby/games/{game}/join"),
        Some(&who.session),
        &extra.to_string(),
    )
}

fn leave(port: u16, game: &str, who: &Account) {
    let (status, answer) = http(
        port,
        "POST",
        &format!("/lobby/games/{game}/leave"),
        Some(&who.session),
        "",
    );
    assert_eq!(status, 204, "leave: {answer}");
}

fn invite(port: u16, from: &Account, to: &Account, game: &str) -> (u16, String) {
    http(
        port,
        "POST",
        "/social/invites",
        Some(&from.session),
        &serde_json::json!({ "tag": to.tag, "game": game }).to_string(),
    )
}

fn close_invite(port: u16, who: &Account, id: &str, body: &str) -> (u16, String) {
    http(
        port,
        "DELETE",
        &format!("/social/invites/{id}"),
        Some(&who.session),
        body,
    )
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // one scenario, start to finish
async fn an_invite_stands_in_for_the_password_once_and_both_are_told_it_was_taken() {
    let gw = spawn_gateway("social_invites_join");
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let cat = account(port, "cat");
    befriend(port, &ann, &bob);
    let (ann_device, bob_device) = (device(port, &ann, 1), device(port, &bob, 2));
    let (mut ann_ws, _) = open(port, &ann, &ann_device).await;
    let (mut bob_ws, _) = open(port, &bob, &bob_device).await;

    let game = room(port, &ann, 3, "kitchen-only");
    let (status, body) = join(port, &game, &bob, &serde_json::json!({}));
    assert_eq!(status, 403, "the room is locked: {body}");

    // The invite: created, and pushed to the invitee as a way to sit down.
    let (status, body) = invite(port, &ann, &bob, &game);
    assert_eq!(status, 201, "{body}");
    let id = json_field(&body, "id").to_owned();
    let pushed = invite_frame(&mut bob_ws, &id).await;
    assert_eq!(pushed.kind, InviteKind::Join);
    assert_eq!(pushed.game, game);
    assert_eq!(pushed.from.tag, ann.tag);
    assert_eq!(pushed.from.handle, ann.handle);
    assert_eq!(pushed.table.name, "Kitchen");
    assert_eq!(
        (pushed.table.seats, pushed.table.taken, pushed.table.locked),
        (3, 1, true)
    );
    assert_eq!(pushed.table.state, "waiting");
    assert!(
        (1..=600).contains(&pushed.expires_in),
        "ten minutes at most: {}",
        pushed.expires_in
    );
    // A socket opened later is handed it with the rest.
    let (mut bob_ws, snapshot) = open(port, &bob, &bob_device).await;
    assert_eq!(snapshot.invites.len(), 1, "{:?}", snapshot.invites);
    assert_eq!(snapshot.invites[0].id, id);

    // It is bob's alone: another player's join with it is the wrong password.
    let (status, body) = join(port, &game, &cat, &serde_json::json!({ "invite": id }));
    assert_eq!(status, 403, "{body}");
    assert!(body.contains("wrong password"), "{body}");
    // So is a made-up one.
    let (status, _) = join(
        port,
        &game,
        &bob,
        &serde_json::json!({ "invite": "01923f3c-7a2b-7c00-8000-0123456789ab" }),
    );
    assert_eq!(status, 403);

    // Bob sits down with it and no password; the invite is spent.
    let (status, body) = join(port, &game, &bob, &serde_json::json!({ "invite": id }));
    assert_eq!(status, 200, "{body}");
    assert!(!json_field(&body, "seat_token").is_empty());
    assert_eq!(
        invite_gone(&mut ann_ws, &id).await,
        Some(InviteAnswer::Accepted),
        "the inviter learns it was taken"
    );
    assert_eq!(
        invite_gone(&mut bob_ws, &id).await,
        Some(InviteAnswer::Accepted),
        "the invitee's other devices stop showing it"
    );
    let (_, snapshot) = open(port, &bob, &bob_device).await;
    assert!(snapshot.invites.is_empty(), "{:?}", snapshot.invites);

    // Once: leaving and coming back with the same invite is a locked door.
    leave(port, &game, &bob);
    let (status, body) = join(port, &game, &bob, &serde_json::json!({ "invite": id }));
    assert_eq!(status, 403, "a spent invite: {body}");
    // The password still opens it.
    let (status, body) = join(
        port,
        &game,
        &bob,
        &serde_json::json!({ "password": "kitchen-only" }),
    );
    assert_eq!(status, 200, "{body}");
}

fn draft(port: u16, who: &Account, body: &serde_json::Value) -> (u16, String) {
    let (method, body) = match body {
        serde_json::Value::Null => ("GET", String::new()),
        body => ("POST", body.to_string()),
    };
    http(port, method, "/lobby/draft", Some(&who.session), &body)
}

/// A draft of four `host` opens behind `password`. Its id.
fn pod(port: u16, host: &Account, password: &str) -> String {
    let (status, answer) = draft(
        port,
        host,
        &serde_json::json!({"Create": {
            "name": "Friday",
            "seats": 4,
            "source": {"Booster": {"set": "DRK"}},
            "password": password,
        }}),
    );
    assert_eq!(status, 200, "a waiting draft: {answer}");
    assert_eq!(json(&answer)["doors"], true);
    let room = &json(&answer)["current"]["room"];
    assert_eq!(room["locked"], !password.is_empty());
    room["id"].as_str().expect("an id").to_owned()
}

fn invite_to_draft(port: u16, from: &Account, to: &Account, pod: &str) -> (u16, String) {
    http(
        port,
        "POST",
        "/social/invites/draft",
        Some(&from.session),
        &serde_json::json!({ "tag": to.tag, "draft": pod }).to_string(),
    )
}

async fn draft_invite_frame(ws: &mut Socket, id: &str) -> wire::DraftInvite {
    let want = id.to_owned();
    let Down::DraftInvite(invite) = wait_for(
        ws,
        "the invite to a draft",
        move |d| matches!(d, Down::DraftInvite(i) if i.id == want),
    )
    .await
    else {
        unreachable!("waited for an invite to a draft")
    };
    invite
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // one scenario, start to finish
async fn an_invite_to_a_draft_opens_its_locked_door_once_and_to_nobody_else() {
    let gw = spawn_gateway("social_invites_draft");
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let cat = account(port, "cat");
    befriend(port, &ann, &bob);
    befriend(port, &cat, &bob);
    let (ann_device, bob_device) = (device(port, &ann, 1), device(port, &bob, 2));
    let (mut ann_ws, _) = open(port, &ann, &ann_device).await;
    let (mut bob_ws, _) = open(port, &bob, &bob_device).await;
    let pod = pod(port, &ann, "kitchen-only");
    let join = |who: &Account, extra: serde_json::Value| {
        let mut body = serde_json::json!({ "id": pod });
        body.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        draft(port, who, &serde_json::json!({ "Join": body }))
    };

    // The list says that it is locked and nothing more of the password.
    let (status, listed) = draft(port, &bob, &serde_json::Value::Null);
    assert_eq!(status, 200, "{listed}");
    assert_eq!(json(&listed)["rooms"][0]["locked"], true);
    assert!(
        !listed.contains("kitchen") && !listed.contains("password"),
        "{listed}"
    );
    assert_eq!(join(&bob, serde_json::json!({})).0, 403);

    // Only a friend, only from a chair, only to this draft.
    for (from, to, id) in [
        (&ann, &cat, &*pod),
        (&cat, &bob, &*pod),
        (&ann, &bob, ""),
        (&ann, &bob, "01923f3c-7a2b-7c00-8000-0123456789ab"),
    ] {
        let (status, body) = invite_to_draft(port, from, to, id);
        assert_eq!(status, 403, "{body}");
    }
    // The draft is no game, so the older route knows nothing of it.
    let (status, body) = invite(port, &ann, &bob, &pod);
    assert_eq!(status, 403, "{body}");

    let (status, body) = invite_to_draft(port, &ann, &bob, &pod);
    assert_eq!(status, 201, "{body}");
    let id = json_field(&body, "id").to_owned();
    let pushed = draft_invite_frame(&mut bob_ws, &id).await;
    assert_eq!((&pushed.draft, &pushed.from.tag), (&pod, &ann.tag));
    assert_eq!(pushed.opens.as_deref(), Some("The Dark"));
    assert_eq!(
        pushed.table,
        wire::TableBrief {
            name: "Friday".into(),
            seats: 4,
            taken: 1,
            state: "waiting".into(),
            locked: true,
        }
    );
    let (mut bob_ws, snapshot) = open(port, &bob, &bob_device).await;
    assert!(snapshot.invites.is_empty(), "{:?}", snapshot.invites);
    assert_eq!(snapshot.draft_invites.len(), 1);
    assert_eq!(snapshot.draft_invites[0].id, id);

    // An invite to a room opens no draft, and this one no room.
    let kitchen = room(port, &cat, 2, "other");
    let (status, body) = invite(port, &cat, &bob, &kitchen);
    assert_eq!(status, 201, "{body}");
    let to_room = json_field(&body, "id").to_owned();
    assert_eq!(join(&bob, serde_json::json!({ "invite": to_room })).0, 403);
    let (status, _) = self::join(port, &kitchen, &bob, &serde_json::json!({ "invite": id }));
    assert_eq!(status, 403);
    leave(port, &kitchen, &cat);
    // Nor is it anybody else's.
    let (status, body) = join(&cat, serde_json::json!({ "invite": id }));
    assert_eq!(status, 403, "{body}");
    assert!(body.contains("wrong password"), "{body}");

    let (status, body) = join(&bob, serde_json::json!({ "invite": id }));
    assert_eq!(status, 200, "{body}");
    assert_eq!(json(&body)["current"]["room"]["players"][1], bob.handle);
    let accepted = Some(InviteAnswer::Accepted);
    assert_eq!(invite_gone(&mut ann_ws, &id).await, accepted);
    assert_eq!(invite_gone(&mut bob_ws, &id).await, accepted);

    // Once. The password still opens it.
    let away = serde_json::json!({ "Leave": { "id": pod } });
    assert_eq!(draft(port, &bob, &away).0, 200);
    assert_eq!(join(&bob, serde_json::json!({ "invite": id })).0, 403);
    let given = serde_json::json!({ "password": "kitchen-only" });
    assert_eq!(join(&bob, given).0, 200);

    // It ends with the start, and nobody is invited to a running draft.
    assert_eq!(draft(port, &bob, &away).0, 200);
    let (_, body) = invite_to_draft(port, &ann, &bob, &pod);
    let late = json_field(&body, "id").to_owned();
    let start = serde_json::json!({ "Start": { "id": pod } });
    assert_eq!(draft(port, &ann, &start).0, 200);
    assert_eq!(invite_gone(&mut bob_ws, &late).await, None);
    assert_eq!(join(&bob, serde_json::json!({ "invite": late })).0, 404);
    assert_eq!(invite_to_draft(port, &ann, &bob, &pod).0, 403);
}

/// Sits down at the draft `pod` with `invite`.
fn join_draft(port: u16, pod: &str, who: &Account, invite: &str) -> u16 {
    let body = serde_json::json!({ "Join": { "id": pod, "invite": invite } });
    draft(port, who, &body).0
}

fn created((status, body): (u16, String)) -> String {
    assert_eq!(status, 201, "{body}");
    json_field(&body, "id").to_owned()
}

#[tokio::test]
async fn an_invite_ends_with_the_friendship_both_ways() {
    let gw = spawn_gateway("social_invites_friendship");
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let cat = account(port, "cat");
    befriend(port, &ann, &bob);
    befriend(port, &ann, &cat);
    let devices = [device(port, &ann, 1), device(port, &bob, 2)];
    let (mut ann_ws, _) = open(port, &ann, &devices[0]).await;
    let (mut bob_ws, _) = open(port, &bob, &devices[1]).await;

    let pod = pod(port, &ann, "kitchen-only");
    let kitchen = room(port, &bob, 2, "other");
    let to_bob = created(invite_to_draft(port, &ann, &bob, &pod));
    let to_cat = created(invite_to_draft(port, &ann, &cat, &pod));
    let to_ann = created(invite(port, &bob, &ann, &kitchen));
    let path = format!("/social/friends/{}", ann.tag);
    let (status, body) = http(port, "DELETE", &path, Some(&bob.session), "");
    assert_eq!(status, 204, "{body}");
    for ws in [&mut ann_ws, &mut bob_ws] {
        // In whatever order, and not the one to cat.
        let mut gone = Vec::new();
        while gone.len() < 2 {
            let end = wait_for(ws, "an end", |d| matches!(d, Down::InviteGone { .. })).await;
            let Down::InviteGone { id, answer: None } = end else {
                panic!("nobody answered: {end:?}");
            };
            gone.push(id);
        }
        assert!(gone.contains(&to_bob) && gone.contains(&to_ann), "{gone:?}");
    }
    assert_eq!(join_draft(port, &pod, &bob, &to_bob), 403);
    let (status, _) = join(
        port,
        &kitchen,
        &ann,
        &serde_json::json!({ "invite": to_ann }),
    );
    assert_eq!(status, 403);

    // Another friend's stands, until that friend is blocked.
    let body = serde_json::json!({ "tag": cat.tag }).to_string();
    let (status, body) = http(port, "POST", "/social/blocks", Some(&ann.session), &body);
    assert_eq!(status, 204, "{body}");
    assert_eq!(invite_gone(&mut ann_ws, &to_cat).await, None);
    assert_eq!(join_draft(port, &pod, &cat, &to_cat), 403);
}

#[tokio::test]
async fn an_invite_ends_when_its_inviter_leaves_and_another_players_stands() {
    let gw = spawn_gateway("social_invites_left");
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let cat = account(port, "cat");
    befriend(port, &ann, &cat);
    befriend(port, &bob, &cat);
    let cat_device = device(port, &cat, 3);
    let (mut cat_ws, _) = open(port, &cat, &cat_device).await;

    let pod = pod(port, &ann, "kitchen-only");
    let word = serde_json::json!({ "id": pod, "password": "kitchen-only" });
    let seated = draft(port, &bob, &serde_json::json!({ "Join": word }));
    assert_eq!(seated.0, 200, "{}", seated.1);
    let by_ann = created(invite_to_draft(port, &ann, &cat, &pod));
    let by_bob = created(invite_to_draft(port, &bob, &cat, &pod));
    let away = serde_json::json!({ "Leave": { "id": pod } });
    assert_eq!(draft(port, &ann, &away).0, 200);
    assert_eq!(invite_gone(&mut cat_ws, &by_ann).await, None);
    assert_eq!(join_draft(port, &pod, &cat, &by_ann), 403);
    assert_eq!(join_draft(port, &pod, &cat, &by_bob), 200);
    for who in [&cat, &bob] {
        assert_eq!(draft(port, who, &away).0, 200);
    }

    let kitchen = room(port, &ann, 4, "other");
    let word = serde_json::json!({ "password": "other" });
    assert_eq!(join(port, &kitchen, &bob, &word).0, 200);
    let by_ann = created(invite(port, &ann, &cat, &kitchen));
    let by_bob = created(invite(port, &bob, &cat, &kitchen));
    leave(port, &kitchen, &ann);
    assert_eq!(invite_gone(&mut cat_ws, &by_ann).await, None);
    let with = |id: &str| join(port, &kitchen, &cat, &serde_json::json!({ "invite": id })).0;
    assert_eq!(with(&by_ann), 403);
    assert_eq!(with(&by_bob), 200);
}

#[tokio::test]
async fn a_player_who_quits_takes_their_invites_and_leaves_the_room_to_the_others() {
    let gw = spawn_gateway("social_invites_depart");
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let cat = account(port, "cat");
    befriend(port, &ann, &cat);
    befriend(port, &bob, &cat);
    let cat_device = device(port, &cat, 3);
    let (mut cat_ws, _) = open(port, &cat, &cat_device).await;
    let kitchen = room(port, &ann, 4, "other");
    let word = serde_json::json!({ "password": "other" });
    assert_eq!(join(port, &kitchen, &bob, &word).0, 200);
    let by_ann = created(invite(port, &ann, &cat, &kitchen));
    let by_bob = created(invite(port, &bob, &cat, &kitchen));
    let quit = http(port, "POST", "/lobby/depart", Some(&ann.session), "");
    assert_eq!(quit.0, 204, "{}", quit.1);
    assert_eq!(invite_gone(&mut cat_ws, &by_ann).await, None);
    let with = |id: &str| join(port, &kitchen, &cat, &serde_json::json!({ "invite": id })).0;
    assert_eq!(with(&by_ann), 403);
    assert_eq!(with(&by_bob), 200);
}

/// Whichever comes first, no invite is left to a draft its inviter is not in.
#[tokio::test]
async fn an_invite_sent_while_its_inviter_leaves_does_not_stay() {
    let gw = spawn_gateway("social_invites_race");
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    befriend(port, &ann, &bob);
    let bob_device = device(port, &bob, 2);
    for round in 0..24_u32 {
        let pod = pod(port, &ann, "");
        std::thread::scope(|both| {
            both.spawn(|| invite_to_draft(port, &ann, &bob, &pod));
            // From the start of the one to its end, a step further each time.
            std::thread::sleep(std::time::Duration::from_micros(250) * round);
            let away = serde_json::json!({ "Leave": { "id": pod } });
            assert_eq!(draft(port, &ann, &away).0, 200);
        });
    }
    let (_, snapshot) = open(port, &bob, &bob_device).await;
    assert!(snapshot.draft_invites.is_empty(), "{snapshot:?}");
}

/// `POST path` by `who` as the address `from`, behind a proxy the gateway
/// trusts: its status.
fn post_from(port: u16, from: &str, who: &Account, path: &str, body: &serde_json::Value) -> u16 {
    use std::io::{Read, Write};
    let body = body.to_string();
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connected");
    write!(
        stream,
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Forwarded-For: {from}\r\n\
         Authorization: Bearer {}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        who.session,
        body.len()
    )
    .expect("written");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("read");
    let status = raw.split_whitespace().nth(1);
    status.and_then(|s| s.parse().ok()).expect("a status")
}

#[tokio::test]
async fn wrong_passwords_are_counted_per_address_over_rooms_and_drafts() {
    let trusted = [("BAYLEE_TRUSTED_PROXIES", "127.0.0.1".to_owned())];
    let gw = spawn_gateway_with("social_doors_address", &trusted);
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let pod = pod(port, &ann, "kitchen-only");
    let kitchen = room(port, &bob, 2, "other");
    let guests: Vec<Account> = (0..3)
        .map(|_| {
            let (status, body) = http(port, "POST", "/auth/guest", None, "{}");
            assert_eq!(status, 200, "{body}");
            Account {
                session: json_field(&body, "token").to_owned(),
                tag: String::new(),
                handle: String::new(),
            }
        })
        .collect();
    let (here, elsewhere) = ("203.0.113.9", "198.51.100.7");
    let to_room = format!("/lobby/games/{kitchen}/join");
    let at_room = |from: &str, who: &Account, word: &str| {
        let body = serde_json::json!({ "password": word });
        post_from(port, from, who, &to_room, &body)
    };
    let at_draft = |from: &str, who: &Account, word: &str| {
        let body = serde_json::json!({ "Join": { "id": pod, "password": word } });
        post_from(port, from, who, "/lobby/draft", &body)
    };
    for guest in &guests[..2] {
        for _ in 0..8 {
            assert_eq!(at_room(here, guest, "wrong"), 403);
            assert_eq!(at_draft(here, guest, "wrong"), 403);
        }
    }
    let late = &guests[2];
    assert_eq!(at_room(here, late, "other"), 429);
    assert_eq!(at_draft(here, late, "kitchen-only"), 429);
    assert_eq!(at_draft(elsewhere, late, "kitchen-only"), 200);
}

#[tokio::test]
async fn a_guesser_at_a_draft_is_stopped_and_odd_doors_are_refused() {
    let gw = spawn_gateway("social_draft_door");
    let port = gw.port;
    let ann = account(port, "ann");
    let eve = account(port, "eve");
    let bob = account(port, "bob");
    let locked = pod(port, &ann, "kitchen-only");
    let join = |who: &Account, body: serde_json::Value| {
        draft(port, who, &serde_json::json!({ "Join": body }))
    };
    // None of these is read as an open door.
    for (key, odd) in [
        ("password", serde_json::json!(1)),
        ("password", serde_json::json!(["kitchen-only"])),
        ("invite", serde_json::json!({ "id": 1 })),
        ("key", serde_json::json!("kitchen-only")),
    ] {
        let (status, body) = join(&eve, serde_json::json!({ "id": locked, key: odd }));
        assert_eq!(status, 400, "{key} {odd}: {body}");
    }
    let long = "x".repeat(70_000);
    let (status, _) = join(&eve, serde_json::json!({ "id": locked, "password": long }));
    assert_eq!(status, 413);

    let guess = |who, word: &str| join(who, serde_json::json!({ "id": locked, "password": word }));
    for at in 0..8 {
        let (status, body) = guess(&eve, &format!("kitchen-{at}"));
        assert_eq!(status, 403, "{body}");
        assert!(body.contains("wrong password"), "{body}");
    }
    // The right word is too late for the guesser, and only for them.
    assert_eq!(guess(&eve, "kitchen-only").0, 429);
    assert_eq!(guess(&bob, "kitchen-only").0, 200);
}

#[tokio::test]
async fn an_invite_is_declined_withdrawn_or_replaced_and_both_sockets_are_told() {
    let gw = spawn_gateway("social_invites_end");
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let cat = account(port, "cat");
    befriend(port, &ann, &bob);
    let (ann_device, bob_device) = (device(port, &ann, 1), device(port, &bob, 2));
    let (mut ann_ws, _) = open(port, &ann, &ann_device).await;
    let (mut bob_ws, _) = open(port, &bob, &bob_device).await;
    let game = room(port, &ann, 3, "kitchen-only");

    // Declined by the invitee, who says so.
    let (status, body) = invite(port, &ann, &bob, &game);
    assert_eq!(status, 201, "{body}");
    let declined = json_field(&body, "id").to_owned();
    invite_frame(&mut bob_ws, &declined).await;
    let (status, body) = close_invite(port, &bob, &declined, r#"{"answer":"declined"}"#);
    assert_eq!(status, 204, "{body}");
    assert_eq!(
        invite_gone(&mut ann_ws, &declined).await,
        Some(InviteAnswer::Declined)
    );
    assert_eq!(
        invite_gone(&mut bob_ws, &declined).await,
        Some(InviteAnswer::Declined)
    );
    let (status, _) = close_invite(port, &bob, &declined, r#"{"answer":"declined"}"#);
    assert_eq!(status, 404, "closed already");
    let (status, _) = join(
        port,
        &game,
        &bob,
        &serde_json::json!({ "invite": declined }),
    );
    assert_eq!(status, 403, "a declined invite opens nothing");

    // Withdrawn by the inviter: nobody answered it.
    let (status, body) = invite(port, &ann, &bob, &game);
    assert_eq!(status, 201, "{body}");
    let withdrawn = json_field(&body, "id").to_owned();
    invite_frame(&mut bob_ws, &withdrawn).await;
    let (status, _) = close_invite(port, &cat, &withdrawn, "");
    assert_eq!(status, 404, "a stranger to it finds none");
    let (status, body) = close_invite(port, &ann, &withdrawn, "");
    assert_eq!(status, 204, "{body}");
    assert_eq!(invite_gone(&mut bob_ws, &withdrawn).await, None);
    assert_eq!(invite_gone(&mut ann_ws, &withdrawn).await, None);

    // The invitee lets it go without a word: no answer either.
    let (status, body) = invite(port, &ann, &bob, &game);
    assert_eq!(status, 201, "{body}");
    let ignored = json_field(&body, "id").to_owned();
    invite_frame(&mut bob_ws, &ignored).await;
    let (status, _) = close_invite(port, &bob, &ignored, "");
    assert_eq!(status, 204);
    assert_eq!(invite_gone(&mut ann_ws, &ignored).await, None);

    // The same inviter asking the same friend for the same table again
    // replaces the first.
    let (_, body) = invite(port, &ann, &bob, &game);
    let first = json_field(&body, "id").to_owned();
    invite_frame(&mut bob_ws, &first).await;
    let (status, body) = invite(port, &ann, &bob, &game);
    assert_eq!(status, 201, "{body}");
    let second = json_field(&body, "id").to_owned();
    assert_ne!(first, second);
    assert_eq!(invite_gone(&mut bob_ws, &first).await, None);
    invite_frame(&mut bob_ws, &second).await;
    let (status, _) = join(port, &game, &bob, &serde_json::json!({ "invite": first }));
    assert_eq!(status, 403, "the replaced one opens nothing");
    let (status, _) = join(port, &game, &bob, &serde_json::json!({ "invite": second }));
    assert_eq!(status, 200);
}

#[tokio::test]
async fn only_a_friend_is_invited_and_only_to_a_table_the_inviter_sits_at() {
    let gw = spawn_gateway("social_invites_refused");
    let port = gw.port;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let cat = account(port, "cat");
    let dan = account(port, "dan");
    let eve = account(port, "eve");
    befriend(port, &ann, &bob);
    befriend(port, &bob, &cat);
    befriend(port, &ann, &cat);

    let mine = room(port, &ann, 3, "");
    let cats = room(port, &cat, 2, "");

    let (status, body) = invite(port, &ann, &dan, &mine);
    assert_eq!(status, 403, "a stranger: {body}");
    // A friend, to a table the inviter is not at, or to none at all.
    let (status, body) = invite(port, &ann, &bob, &cats);
    assert_eq!(status, 403, "{body}");
    assert!(body.contains("do not sit at that table"), "{body}");
    let (status, _) = invite(port, &ann, &bob, "no-such-game");
    assert_eq!(status, 403);
    // The table a friend sits at is the friend's to invite to, not a bystander's.
    let (status, _) = invite(port, &bob, &ann, &mine);
    assert_eq!(status, 403, "bob does not sit at ann's table");
    // Seated, an invitee may invite on: cat sits down with ann.
    let (status, body) = join(port, &mine, &cat, &serde_json::json!({}));
    assert_eq!(status, 200, "{body}");
    let (status, body) = invite(port, &cat, &bob, &mine);
    assert_eq!(status, 201, "a player seated there: {body}");

    // A room without a free chair has nothing to offer a friend.
    befriend(port, &ann, &eve);
    let (status, body) = invite(port, &ann, &eve, &mine);
    assert_eq!(status, 201, "one chair is free: {body}");
    let (status, body) = join(port, &mine, &bob, &serde_json::json!({}));
    assert_eq!(status, 200, "{body}");
    let (status, body) = invite(port, &ann, &eve, &mine);
    assert_eq!(status, 403, "no chair is free now: {body}");
    assert!(body.contains("no chair or watching"), "{body}");

    // A guest has no friends to invite.
    let (status, body) = http(port, "POST", "/auth/guest", None, "{}");
    assert_eq!(status, 200, "{body}");
    let guest = Account {
        session: json_field(&body, "token").to_owned(),
        tag: ann.tag.clone(),
        handle: ann.handle.clone(),
    };
    let (status, _) = invite(port, &guest, &ann, &mine);
    assert_eq!(status, 403);
}

#[tokio::test]
async fn a_running_table_is_offered_to_watch_only_when_it_allows_spectators() {
    let gw = spawn_gateway("social_invites_watch");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let ann = account(port, "ann");
    let bob = account(port, "bob");
    let cat = account(port, "cat");
    befriend(port, &ann, &bob);
    befriend(port, &cat, &bob);
    let bob_device = device(port, &bob, 2);
    let (mut bob_ws, _) = open(port, &bob, &bob_device).await;

    let closed = running_table(port, &ann, false);
    let (status, body) = invite(port, &ann, &bob, &closed);
    assert_eq!(status, 403, "a table that allows no spectators: {body}");

    let open_table = running_table(port, &cat, true);
    let (status, body) = invite(port, &cat, &bob, &open_table);
    assert_eq!(status, 201, "{body}");
    let id = json_field(&body, "id").to_owned();
    let pushed = invite_frame(&mut bob_ws, &id).await;
    assert_eq!(pushed.kind, InviteKind::Watch);
    assert_eq!(pushed.table.state, "playing");
    assert_eq!(pushed.game, open_table);

    // A watch invite points at the table; it is no chair and no password.
    let (status, body) = join(
        port,
        &open_table,
        &bob,
        &serde_json::json!({ "invite": id }),
    );
    assert_eq!(status, 409, "a running table takes no new player: {body}");
    let (status, body) = close_invite(port, &bob, &id, r#"{"answer":"declined"}"#);
    assert_eq!(status, 204, "{body}");
}

/// A visit ends with the player's permission.
async fn ends(watcher: &mut Socket) {
    let ended = async { while let Some(Ok(_)) = watcher.next().await {} };
    let ended = tokio::time::timeout(WAIT_BUDGET, ended).await;
    ended.expect("the spectator's socket closes");
}

/// A player whose friends are at Central: the gateway knows none of them, so
/// the seat answers for each visit, for the ticket and again at the door.
#[tokio::test]
async fn friend_watch_at_central_asks_the_seat_and_refuses_at_one_pace() {
    use crate::stub_central::{Stub, gateway, linked_as};
    use std::time::{Duration, Instant};
    async fn answer(seat: &mut Socket, viewer: &Account, allow: bool) {
        let asked = wait_for(seat, "a question", |d| matches!(d, Down::WatchAsk { .. })).await;
        let Down::WatchAsk { request, tag, .. } = asked else {
            unreachable!("waited for a question")
        };
        assert_eq!(tag, viewer.tag, "the signed tag, not one the viewer names");
        send_up(seat, &Up::WatchAnswer { request, allow }).await;
    }
    let stub = Stub::serve(Duration::ZERO);
    let (gw, _settings) = gateway(&stub, "friend_watch_central");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let player = signed_in(port, linked_as(&gw, &stub, 1, 0x4a01));
    let viewer = signed_in(port, linked_as(&gw, &stub, 2, 0x4a02));
    let (mut seat, _) = open(port, &player, &device(port, &player, 31)).await;
    let game = running_table(port, &player, true);
    let body = serde_json::json!({"socket":"friend_watch","game":game,"tag":player.tag});
    let ticket = || {
        let (session, body) = (viewer.session.clone(), body.to_string());
        let asked = move || {
            let began = Instant::now();
            (ask_ticket(port, &session, &body), began.elapsed())
        };
        async move { tokio::task::spawn_blocking(asked).await.expect("asked") }
    };
    let ((status, said), _) = ticket().await;
    assert_eq!(status, 422, "a client that never offered its game: {said}");
    let offer = Up::WatchOffer {
        game: game.clone(),
        previous: None,
    };
    send_up(&mut seat, &offer).await;
    wait_for(&mut seat, "own game", |d| {
        matches!(d, Down::WatchOffer { .. })
    })
    .await;

    // Offering a game alone grants no permission on a new gateway.
    let ((status, _), _) = ticket().await;
    assert_eq!(status, 403);
    let on = r#"{"share_table":true,"friend_watch":true,"requests_open":true,
        "whispers_from":"friends"}"#;
    let (status, said) = http(port, "PUT", "/social/settings", Some(&player.session), on);
    assert_eq!(status, 204, "{said}");
    let (((status, bought), _), ()) = tokio::join!(ticket(), answer(&mut seat, &viewer, true));
    assert_eq!(status, 200, "{bought}");
    let url = format!(
        "ws://127.0.0.1:{port}{}",
        baylee_protocol::watch_socket_path(&game, json_field(&bought, "ticket"))
    );
    let (door, ()) = tokio::join!(
        tokio_tungstenite::connect_async(&url),
        answer(&mut seat, &viewer, false)
    );
    assert!(door.is_err(), "the seat took its word back before the door");

    let pace = Duration::from_secs(5);
    let (((status, _), took), ()) = tokio::join!(ticket(), answer(&mut seat, &viewer, false));
    assert_eq!(status, 403);
    assert!(took >= pace, "a no was told after {took:?}");
    let off = r#"{"share_table":true,"friend_watch":false,"requests_open":true,
        "whispers_from":"friends"}"#;
    let (status, said) = http(port, "PUT", "/social/settings", Some(&player.session), off);
    assert_eq!(status, 204, "{said}");
    let ((status, _), took) = ticket().await;
    assert_eq!(status, 403);
    assert!(took >= pace, "the switch was told after {took:?}");
}

#[tokio::test]
async fn friend_watch_checks_the_door_twice_and_tells_only_the_player() {
    let gw = spawn_gateway("friend_watch");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let player = account(port, "player");
    let viewer = account(port, "viewer");
    let stranger = account(port, "stranger");
    let (mut socket, _) = open(port, &player, &device(port, &player, 25)).await;
    let game = running_table(port, &player, true);
    let watch = |who: &Account| {
        let body = serde_json::json!({"socket":"friend_watch","game":game,"tag":player.tag});
        ask_ticket(port, &who.session, &body.to_string())
    };
    let settings = |share, allow| {
        let body = serde_json::json!({"share_table":share,"friend_watch":allow,
            "whispers_from":"friends","requests_open":true});
        assert_eq!(
            http(
                port,
                "PUT",
                "/social/settings",
                Some(&player.session),
                &body.to_string()
            )
            .0,
            204
        );
    };
    send_up(
        &mut socket,
        &Up::WatchOffer {
            game: game.clone(),
            previous: None,
        },
    )
    .await;
    wait_for(
        &mut socket,
        "own game",
        |frame| matches!(frame, Down::WatchOffer { game: id, seats: 2, .. } if *id == game),
    )
    .await;
    assert_eq!(watch(&stranger).0, 403);
    befriend(port, &player, &viewer);
    settings(true, false);
    wait_for(
        &mut socket,
        "settings on the playing device",
        |frame| matches!(frame, Down::Snapshot(s) if s.watch_offers && !s.settings.friend_watch),
    )
    .await;
    let old = r#"{"share_table":true,"requests_open":true,"whispers_from":"friends"}"#;
    assert_eq!(
        http(port, "PUT", "/social/settings", Some(&player.session), old).0,
        204
    );
    assert_eq!(
        watch(&viewer).0,
        403,
        "an older client cannot reset an opt-out"
    );
    for (share, allow) in [(true, false), (false, true)] {
        settings(share, allow);
        assert_eq!(watch(&viewer).0, 403);
    }
    settings(true, true);
    let bought = || {
        let (status, answer) = watch(&viewer);
        assert_eq!(status, 200);
        let path = baylee_protocol::watch_socket_path(&game, json_field(&answer, "ticket"));
        format!("ws://127.0.0.1:{port}{path}")
    };
    let mut watcher = dial(&bought()).await.expect("a friend watches");
    wait_for(&mut socket, "named viewer", |frame| matches!(frame, Down::Watching { game: id, tag } if *id == game && *tag == viewer.tag)).await;
    settings(true, false);
    ends(&mut watcher).await;
    settings(true, true);
    let door = bought();
    let remove = format!("/social/friends/{}", viewer.tag);
    assert_eq!(
        http(port, "DELETE", &remove, Some(&player.session), "").0,
        204
    );
    assert!(dial(&door).await.is_none());
    assert_eq!(watch(&viewer).0, 403);
    befriend(port, &player, &viewer);
    let block = serde_json::json!({"tag":viewer.tag});
    assert_eq!(
        http(
            port,
            "POST",
            "/social/blocks",
            Some(&player.session),
            &block.to_string()
        )
        .0,
        204
    );
    assert_eq!(watch(&viewer).0, 403);
}
