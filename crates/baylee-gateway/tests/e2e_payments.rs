//! End-to-end test for payment samples (`POST /training/payments`,
//! `docs/protocol.md` §"Payment samples").
//!
//! A signed-in account's client sends one sample a confirmed payment. The
//! gateway keeps a sample of its shape as it was sent, in a row that names
//! no account, and refuses what is not one: a field the shape does not
//! name, a body over its bound, a request without a session, and a guest's.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use common::{http, json_field, login, spawn_gateway};

const PATH: &str = "/training/payments";

fn sample() -> String {
    r#"{"format":1,"planner":1,"paying":"spell","card":{"index":9,"face":0},
        "cost":"{1}{G}","pool":[0,0,0,0,0,0],"life":20,"own_turn":true,
        "sources":[{"card":{"index":7,"face":0},"ability":null,"colors":16,"amount":1,"priced":false},
                   {"card":{"index":7,"face":0},"ability":null,"colors":16,"amount":1,"priced":false}],
        "hand":[{"index":11,"face":0}],
        "first":[{"source":0,"color":null},{"source":1,"color":null}],
        "paid":[{"source":0,"color":null},{"source":1,"color":null}],
        "struck":[]}"#
        .to_owned()
}

#[test]
fn a_payment_sample_is_kept_without_its_account_and_refused_out_of_shape() {
    let gw = spawn_gateway("payments");
    let token = login(gw.port, "tapper", "Tapper");

    let (status, body) = http(gw.port, "POST", PATH, Some(&token), &sample());
    assert_eq!(status, 204, "a sample of its shape: {body}");
    assert_eq!(gw.scalar("SELECT count(*) FROM payment_sample"), 1);
    let kept = gw.text("SELECT body::text FROM payment_sample");
    assert!(
        kept.contains("\"cost\": \"{1}{G}\"") && !kept.contains("tapper"),
        "kept as sent, naming nobody: {kept}"
    );

    let extra = sample().replacen("\"life\":20", "\"life\":20,\"who\":\"tapper\"", 1);
    let (status, body) = http(gw.port, "POST", PATH, Some(&token), &extra);
    assert_eq!(status, 400, "a field the shape does not name: {body}");

    let unknown = sample().replacen("\"source\":1", "\"source\":7", 1);
    let (status, body) = http(gw.port, "POST", PATH, Some(&token), &unknown);
    assert_eq!(status, 400, "a tap that names no source: {body}");

    let big = format!("{}{}", sample(), " ".repeat(9 * 1024));
    let (status, _) = http(gw.port, "POST", PATH, Some(&token), &big);
    assert_eq!(status, 413, "over 8 KiB");

    let (status, _) = http(gw.port, "POST", PATH, None, &sample());
    assert_eq!(status, 401, "no session, no sample");

    let (status, answer) = http(gw.port, "POST", "/auth/guest", None, "{}");
    assert_eq!(status, 200, "guest: {answer}");
    let guest = json_field(&answer, "token").to_string();
    let (status, body) = http(gw.port, "POST", PATH, Some(&guest), &sample());
    assert_eq!(status, 403, "a guest sends none: {body}");

    assert_eq!(
        gw.scalar("SELECT count(*) FROM payment_sample"),
        1,
        "nothing refused was kept"
    );
}
