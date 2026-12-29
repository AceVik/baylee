//! What the Central barrier may be held up by.
//!
//! A sign-in that fixes a legacy account's link takes the barrier exclusively,
//! so every request holds it shared. A request that holds it for long therefore
//! keeps that sign-in out, and one that only waits for it stalls every route
//! behind that sign-in, which is why no other sign-in takes it. Against a stub
//! Central on loopback.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;
use crate::stub_central;

use common::http;
use std::io::Write;
use std::time::{Duration, Instant};
use stub_central::{Stub, gateway, gateway_with, linked};

/// The session of whoever signs in.
const SIGNING_IN: u8 = 7;

/// The session of whoever has a slow request.
const SLOW: u8 = 9;

/// How long a request is held up: past the barrier's five seconds.
const SLOW_BY_SECS: u32 = 7;

/// Waits until Postgres holds the `deck` table locked for the session that
/// began locking it, at most ten seconds. Slept for 300 ms instead, the
/// session was not yet connected under load and a request meant to wait ran
/// past a lock nobody held ("the request took 201ms", a land at load 30).
pub(crate) fn until_the_decks_are_locked(gw: &common::Gateway) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while gw.scalar(
        "SELECT count(*) FROM pg_locks l \
         JOIN pg_class c ON c.oid = l.relation \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE c.relname = 'deck' AND n.nspname = current_schema() \
         AND l.mode = 'AccessExclusiveLock' AND l.granted",
    ) == 0
    {
        assert!(Instant::now() < deadline, "the deck table was never locked");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A fresh sign-in as [`SIGNING_IN`]: its status and how long it took.
fn sign_in(stub: &Stub, port: u16) -> (u16, Duration) {
    let started = Instant::now();
    let (status, _) = stub.sign_in(port, SIGNING_IN);
    (status, started.elapsed())
}

/// A stranger who starts a request and never finishes its body holds up
/// nobody's sign-in. It takes no account and no secret, so if this held the
/// barrier one connection would keep a gateway's players out. The account
/// signing in moved here from before Central, so this is the sign-in that
/// needs the barrier.
#[test]
fn a_body_that_never_arrives_holds_up_no_sign_in() {
    let stub = Stub::serve(Duration::ZERO);
    let (gw, _settings) = gateway(&stub, "barrier_body");
    stub.knows(SIGNING_IN);
    let session = common::login(gw.port, "moving", "Moving");
    let (status, me) = http(gw.port, "GET", "/me", Some(&session), "");
    assert_eq!(status, 200, "{me}");
    let legacy = common::json_field(&me, "id").to_owned();
    let mut stalled = std::net::TcpStream::connect(("127.0.0.1", gw.port)).expect("connected");
    stalled
        .write_all(
            b"POST /auth/guest HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\
              Content-Length: 100\r\n\r\n{",
        )
        .expect("written");
    std::thread::sleep(Duration::from_millis(300));
    let started = Instant::now();
    let (status, answer) = stub.sign_in_moved(gw.port, SIGNING_IN, &legacy);
    let took = started.elapsed();
    eprintln!("a stalled body: sign-in {status} in {took:?}");
    assert_eq!(status, 200, "{answer}");
    assert!(took < Duration::from_secs(3), "{took:?}");
    assert_eq!(
        http(gw.port, "GET", "/me", Some(&session), "").0,
        401,
        "the move ended the password session"
    );
}

/// A sign-in that fixes no link has nothing to drain requests for, so a slow
/// request of somebody else's does not stand in its way. The request here is
/// slow on a table no sign-in reads.
#[test]
fn a_slow_request_holds_up_no_sign_in_of_a_linked_account() {
    let stub = Stub::serve(Duration::ZERO);
    let (gw, _settings) = gateway(&stub, "barrier_slow");
    linked(&gw, &stub, SIGNING_IN);
    let bearer = linked(&gw, &stub, SLOW);
    let port = gw.port;
    let (status, took) = std::thread::scope(|scope| {
        let locked = format!(
            "BEGIN; LOCK TABLE deck IN ACCESS EXCLUSIVE MODE; \
             SELECT pg_sleep({SLOW_BY_SECS}); COMMIT;"
        );
        let gw = &gw;
        scope.spawn(move || gw.sql(&locked));
        until_the_decks_are_locked(gw);
        let slow = scope.spawn(move || {
            let started = Instant::now();
            let (status, _) = http(port, "GET", "/decks", Some(&bearer), "");
            (status, started.elapsed())
        });
        std::thread::sleep(Duration::from_millis(300));
        let signed_in = sign_in(&stub, port);
        let (status, slow_took) = slow.join().expect("the slow request");
        eprintln!("the slow request: {status} in {slow_took:?}");
        assert!(
            slow_took > Duration::from_secs(5),
            "nothing held the barrier: the request took {slow_took:?}"
        );
        signed_in
    });
    eprintln!("a slow request: sign-in {status} in {took:?}");
    assert_eq!(status, 200);
    assert!(took < Duration::from_secs(3), "{took:?}");
}

/// A sign-in that links nothing has nothing to drain requests for either: on a
/// gateway that opens no new account it is refused however often it is tried,
/// and any Central account can try. It must not make every route wait behind
/// somebody's slow request.
#[test]
fn a_sign_in_that_opens_no_account_stalls_no_route() {
    let stub = Stub::serve(Duration::ZERO);
    let (gw, _settings) = gateway_with(
        &stub,
        "barrier_closed",
        &[
            ("BAYLEE_REGISTRATION", "off".into()),
            ("BAYLEE_AUTH_MODE", "mixed".into()),
        ],
    );
    stub.knows(SIGNING_IN);
    let (status, answer) = http(gw.port, "POST", "/auth/guest", None, "{}");
    assert_eq!(status, 200, "{answer}");
    let bearer = common::json_field(&answer, "token").to_owned();
    let port = gw.port;
    let ((status, signing_in_took), other_took) = std::thread::scope(|scope| {
        let locked = format!(
            "BEGIN; LOCK TABLE deck IN ACCESS EXCLUSIVE MODE; \
             SELECT pg_sleep({SLOW_BY_SECS}); COMMIT;"
        );
        let gw = &gw;
        scope.spawn(move || gw.sql(&locked));
        until_the_decks_are_locked(gw);
        let slow = scope.spawn(move || {
            let started = Instant::now();
            let _ = http(port, "GET", "/decks", Some(&bearer), "");
            started.elapsed()
        });
        std::thread::sleep(Duration::from_millis(300));
        let signing_in = scope.spawn(|| sign_in(&stub, port));
        std::thread::sleep(Duration::from_millis(300));
        let started = Instant::now();
        let (status, _) = http(port, "GET", "/info", None, "");
        let other_took = started.elapsed();
        assert_eq!(status, 200);
        let slow_took = slow.join().expect("the slow request");
        assert!(
            slow_took > Duration::from_secs(5),
            "nothing held the barrier: the request took {slow_took:?}"
        );
        (signing_in.join().expect("the sign-in"), other_took)
    });
    eprintln!("a refused sign-in: {status} in {signing_in_took:?}, another route {other_took:?}");
    assert_eq!(status, 503, "this gateway opens no account");
    assert!(
        signing_in_took < Duration::from_secs(3),
        "{signing_in_took:?}"
    );
    assert!(other_took < Duration::from_secs(3), "{other_took:?}");
}
