//! Chat between real clients over real servers (`cargo dev central chat`,
//! `docs/dev/e2e.md` §"Chat between real clients").
//!
//! Each client is a process of its own ([`peer`]) with the client's whole
//! chat in it, and the servers are Baylee Central and a gateway with a
//! database of their own. Nothing here opens a window or leaves loopback.
mod client;
mod history;
mod old;
mod peer;
mod tables;

use client::{Client, Machine, Player, Servers, arrived, sent};
use serde_json::json;

/// Not a test: the process a [`Client`] is. Run without its director it does
/// nothing.
#[test]
#[ignore = "started by the tests beside it"]
fn a_client_of_its_own() {
    if std::env::var_os("BAYLEE_CHAT_PEER").is_none() {
        return;
    }
    let password =
        std::env::var("BAYLEE_CHAT_SERVERS_PASSWORD").expect("`cargo dev central chat` sets it");
    peer::run(&password);
}

/// The one who asks and the one who accepts become friends.
fn befriend(asks: (&mut Client, &Player), accepts: (&mut Client, &Player)) {
    asks.0
        .tell(&json!({ "do": "add_friend", "handle": accepts.1.handle }));
    accepts.0.until("the request arrives", |s| {
        s["incoming"]
            .as_array()
            .is_some_and(|tags| tags.contains(&json!(asks.1.tag)))
    });
    accepts
        .0
        .tell(&json!({ "do": "accept", "tag": asks.1.tag }));
    for (client, friend) in [(asks.0, accepts.1), (accepts.0, asks.1)] {
        client.until("they are friends", |s| {
            s["friends"]
                .as_array()
                .is_some_and(|tags| tags.contains(&json!(friend.tag)))
        });
    }
}

/// `text` from `from` is taken and arrives at `to`.
fn passes(from: &mut Client, to: &mut Client, conv: &str, text: &str) {
    from.say(conv, text);
    from.until("it is sent", |s| sent(s, conv, text));
    to.until("it arrives", |s| arrived(s, conv, text));
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn two_friends_write_to_each_other() {
    let servers = Servers::stand();
    let (ada, ben) = (
        Player::register(&servers, "ada"),
        Player::register(&servers, "ben"),
    );
    let (one, two) = (Machine::new(), Machine::new());
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    befriend((&mut a, &ada), (&mut b, &ben));
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "hello Ben");
    passes(&mut b, &mut a, &conv, "hello Ada");
    assert_eq!(servers.stored_from(&ben.tag), 1);
}
