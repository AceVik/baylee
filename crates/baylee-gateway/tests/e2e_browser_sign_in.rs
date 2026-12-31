//! The browser client's sign-in
//! (`docs/history/2026-12-30-proposals/browser-sign-in.md`), from the code
//! baylee.app sent the page back with to the session and its end. Against a
//! stub Central on loopback; the browser is the few lines at the top.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;
use crate::stub_central;

use common::{Gateway, http, json_field};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use stub_central::{Says, Stub, gateway};

const PLAYER: u8 = 1;
const OTHER: u8 = 2;

/// What the page's own tab keeps while the player is on baylee.app.
const VERIFIER: [u8; 32] = [0x5a; 32];

/// The cookie's name on a loopback origin.
const COOKIE: &str = "baylee-play";

struct Answer {
    status: u16,
    head: String,
    body: String,
}

/// A browser with the gateway's page open: its one cookie, and the headers a
/// browser puts on the page's own requests.
struct Browser {
    port: u16,
    cookie: Option<String>,
    /// What the server in front of the gateway says it is behind, if one does.
    from: Option<String>,
}

impl Browser {
    const fn new(port: u16) -> Self {
        Self {
            port,
            cookie: None,
            from: None,
        }
    }

    /// Behind this address, told by a proxy the gateway trusts.
    fn behind(port: u16, from: &str) -> Self {
        Self {
            from: Some(from.to_owned()),
            ..Self::new(port)
        }
    }

    /// Another holder of the same cookie.
    fn copy(&self) -> Self {
        Self {
            port: self.port,
            cookie: self.cookie.clone(),
            from: self.from.clone(),
        }
    }

    fn post(&mut self, path: &str, body: &str) -> Answer {
        let origin = format!("http://127.0.0.1:{}", self.port);
        let answer = self.post_as(
            path,
            &[
                ("Origin", &origin),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
            ],
            body,
        );
        for line in answer.head.lines() {
            let Some(set) = line.strip_prefix("set-cookie: ") else {
                continue;
            };
            for attribute in ["path=/", "httponly", "samesite=strict", "max-age="] {
                assert!(set.to_lowercase().contains(attribute), "{set}");
            }
            let value = set
                .strip_prefix(&format!("{COOKIE}="))
                .expect("the one cookie this gateway sets")
                .split(';')
                .next()
                .unwrap();
            self.cookie = (!value.is_empty()).then(|| value.to_owned());
        }
        answer
    }

    /// With exactly these headers and the cookie.
    fn post_as(&self, path: &str, headers: &[(&str, &str)], body: &str) -> Answer {
        let mut stream = std::net::TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        let mut head = format!("POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n");
        for (name, value) in headers {
            head.extend([name, ": ", value, "\r\n"]);
        }
        if let Some(from) = &self.from {
            head.extend(["X-Forwarded-For: ", from, "\r\n"]);
        }
        if let Some(cookie) = &self.cookie {
            head.extend(["Cookie: theme=dark; ", COOKIE, "=", cookie, "\r\n"]);
        }
        write!(
            stream,
            "{head}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut raw = String::new();
        stream.read_to_string(&mut raw).unwrap();
        let (head, body) = raw.split_once("\r\n\r\n").unwrap();
        Answer {
            status: head.split_whitespace().nth(1).unwrap().parse().unwrap(),
            head: head.to_owned(),
            body: body.to_owned(),
        }
    }

    fn login(&mut self, code: &str, verifier: &[u8; 32]) -> Answer {
        self.post("/auth/browser/login", &sign_in(code, verifier))
    }

    /// The bearer of a page that starts, as `resume` answers it.
    fn bearer(&mut self) -> String {
        let answer = self.post("/auth/browser/resume", "{}");
        assert_eq!(answer.status, 200, "{}", answer.body);
        assert!(answer.head.contains("cache-control: no-store"));
        json_field(&answer.body, "token").to_owned()
    }
}

fn sign_in(code: &str, verifier: &[u8; 32]) -> String {
    let digit = |n: u8| char::from_digit(u32::from(n), 16).unwrap();
    let verifier: String = verifier
        .iter()
        .flat_map(|byte| [digit(byte >> 4), digit(byte & 15)])
        .collect();
    serde_json::json!({ "code": code, "verifier": verifier }).to_string()
}

fn me(gw: &Gateway, bearer: &str) -> u16 {
    http(gw.port, "GET", "/me", Some(bearer), "").0
}

/// A gateway whose Central serves a browser's sign-in, and a signed-in browser.
fn signed_in(label: &str) -> (Stub, Gateway, stub_central::Settings, Browser) {
    let stub = Stub::serve(Duration::ZERO);
    stub.serves_web_play(true);
    stub.knows(PLAYER);
    let (gw, settings) = gateway(&stub, label);
    eventually("the page is offered the way", || offered(&gw));
    let mut browser = Browser::new(gw.port);
    let code = stub.code(PLAYER, &VERIFIER);
    let answer = browser.login(&code, &VERIFIER);
    assert_eq!(answer.status, 204, "{}", answer.body);
    assert!(answer.body.is_empty(), "no token in the answer");
    assert!(browser.cookie.is_some());
    (stub, gw, settings, browser)
}

#[test]
fn a_code_becomes_a_session_that_a_reload_finds_again() {
    let (stub, gw, _settings, mut browser) = signed_in("browser_whole");
    let first = browser.bearer();
    assert_eq!(me(&gw, &first), 200);
    // A reload: a new bearer for the same session.
    let cookie = browser.cookie.clone();
    let second = browser.bearer();
    assert_ne!(browser.cookie, cookie, "the secret changes with each use");
    assert_eq!(me(&gw, &second), 200);
    // The session is an account's here like any other.
    let deck = r#"{"name":"From a browser","cards":["60 Forest"],"commanders":[]}"#;
    let (status, said) = http(gw.port, "POST", "/decks", Some(&second), deck);
    assert_eq!(status, 200, "{said}");
    assert!(!stub.web_ended(PLAYER));
}

/// The page that is asked by anything but itself says nothing, and a code
/// survives being carried to the wrong door.
#[test]
fn only_the_gateways_own_page_is_heard() {
    let stub = Stub::serve(Duration::ZERO);
    stub.serves_web_play(true);
    stub.knows(PLAYER);
    let (gw, _settings) = gateway(&stub, "browser_own_page");
    eventually("the page is offered the way", || offered(&gw));
    let own = format!("http://127.0.0.1:{}", gw.port);
    let mut browser = Browser::new(gw.port);
    let code = stub.code(PLAYER, &VERIFIER);
    let body = sign_in(&code, &VERIFIER);
    let json = ("Content-Type", "application/json");
    let here = ("Sec-Fetch-Site", "same-origin");
    for headers in [
        vec![json, here],
        vec![("Origin", "https://baylee.app"), here, json],
        vec![("Origin", "null"), here, json],
        vec![
            ("Origin", own.as_str()),
            ("Origin", own.as_str()),
            here,
            json,
        ],
        vec![("Origin", own.as_str()), json],
        vec![
            ("Origin", own.as_str()),
            ("Sec-Fetch-Site", "same-site"),
            json,
        ],
        vec![
            ("Origin", own.as_str()),
            ("Sec-Fetch-Site", "cross-site"),
            json,
        ],
        vec![
            ("Origin", own.as_str()),
            here,
            ("Content-Type", "text/plain"),
        ],
        vec![("Origin", own.as_str()), here],
    ] {
        for path in ["login", "resume", "logout"] {
            let answer = browser.post_as(&format!("/auth/browser/{path}"), &headers, &body);
            assert_eq!(answer.status, 403, "{path} {headers:?}");
            assert!(!answer.head.contains("set-cookie"), "{path} {headers:?}");
        }
    }
    assert_eq!(browser.login(&code, &VERIFIER).status, 204);
}

#[test]
fn a_code_is_good_once_and_only_with_its_verifier() {
    let stub = Stub::serve(Duration::ZERO);
    stub.serves_web_play(true);
    stub.knows(PLAYER);
    let (gw, _settings) = gateway(&stub, "browser_code");
    eventually("the page is offered the way", || offered(&gw));
    let mut browser = Browser::new(gw.port);
    let code = stub.code(PLAYER, &VERIFIER);
    assert_eq!(browser.login(&code, &[1; 32]).status, 401);
    assert_eq!(
        browser.login(&code, &VERIFIER).status,
        401,
        "a wrong verifier spends it"
    );
    let code = stub.code(PLAYER, &VERIFIER);
    assert_eq!(browser.login(&code, &VERIFIER).status, 204);
    let mut other = Browser::new(gw.port);
    assert_eq!(other.login(&code, &VERIFIER).status, 401, "spent");
    assert!(other.cookie.is_none());
    for nonsense in ["", "{}", r#"{"code":"x","verifier":"y"}"#] {
        assert_eq!(other.post("/auth/browser/login", nonsense).status, 400);
    }
    assert_eq!(other.post("/auth/browser/resume", "{}").status, 401);
}

/// Of two who hold one cookie, only one goes on: the other comes with a secret
/// that was already replaced, and signs in again. The session is not taken from
/// the player at the table, who may be that very player in another window.
#[test]
fn a_copied_cookie_is_good_for_one_holder() {
    let (stub, gw, _settings, mut browser) = signed_in("browser_copied");
    let mut copy = browser.copy();
    browser.bearer();
    let own = browser.bearer();
    let answer = copy.post("/auth/browser/resume", "{}");
    assert_eq!(answer.status, 401);
    assert!(copy.cookie.is_none(), "that browser's cookie is taken away");
    // And its player hears why, which no other end of a session says.
    let said = baylee_protocol::refusal::Refusal::read(answer.body.as_bytes());
    assert_eq!(said.unwrap().code, "continued_elsewhere");
    let answer = copy.post("/auth/browser/resume", "{}");
    assert_eq!((answer.status, answer.body.as_str()), (401, ""));
    assert_eq!(me(&gw, &own), 200, "the other one plays on");
    assert!(!stub.web_ended(PLAYER));
    let own = browser.bearer();
    // The holder who was turned away signs in again, which is one session an
    // account: what is left of the copied one finds nothing.
    let code = stub.code(PLAYER, &VERIFIER);
    assert_eq!(copy.login(&code, &VERIFIER).status, 204);
    assert_eq!(me(&gw, &copy.bearer()), 200);
    assert_eq!(browser.post("/auth/browser/resume", "{}").status, 401);
    let _ = own;
}

/// The player is the one who holds the old secret: a copy of the cookie was
/// turned twice. Signing out still ends the session, the copy's bearer with it.
#[test]
fn signing_out_ends_a_session_somebody_else_carried_on() {
    let (stub, gw, _settings, mut browser) = signed_in("browser_taken");
    let mut copy = browser.copy();
    copy.bearer();
    let taken = copy.bearer();
    assert_eq!(me(&gw, &taken), 200);
    assert_eq!(browser.post("/auth/browser/logout", "{}").status, 204);
    assert_eq!(me(&gw, &taken), 401);
    assert_eq!(copy.post("/auth/browser/resume", "{}").status, 401);
    eventually("Central hears of it", || stub.web_ended(PLAYER));
}

/// A page that was left while it asked, and the one after it: both came with
/// one secret, and the answer to the first may arrive last. Whichever cookie
/// the browser then keeps is the one that counts.
#[test]
fn two_answers_in_either_order_sign_nobody_out() {
    let (_stub, gw, _settings, browser) = signed_in("browser_swapped");
    let (mut one, mut other) = (browser.copy(), browser.copy());
    let bearers = std::thread::scope(|both| {
        let first = both.spawn(|| one.bearer());
        let second = other.bearer();
        [first.join().unwrap(), second]
    });
    for bearer in bearers {
        assert_eq!(me(&gw, &bearer), 200);
    }
    assert_eq!(one.cookie, other.cookie, "one secret for both");
    assert_eq!(me(&gw, &one.bearer()), 200);
}

/// A second holder who comes right behind the player, while the old secret is
/// still the one before: once the player's page used its bearer, they are told
/// different values, and only one of the two goes on.
#[test]
fn a_copy_that_follows_at_once_does_not_keep_up() {
    let (_stub, gw, _settings, mut browser) = signed_in("browser_behind");
    let mut copy = browser.copy();
    let own = browser.bearer();
    assert_eq!(me(&gw, &own), 200);
    copy.bearer();
    assert_ne!(browser.cookie, copy.cookie);
    let both = [
        browser.post("/auth/browser/resume", "{}").status,
        copy.post("/auth/browser/resume", "{}").status,
    ];
    assert_eq!(both, [401, 200], "the player hears of it");
}

/// A sign-out while the page still waits for the word of Central, which a
/// gateway that just started asks for: the session does not come back.
#[test]
fn a_sign_out_outruns_a_question_under_way() {
    let stub = Stub::serve(Duration::from_millis(700));
    stub.serves_web_play(true);
    stub.knows(PLAYER);
    let (mut gw, _settings) = gateway(&stub, "browser_outrun");
    let mut browser = Browser::new(gw.port);
    let code = stub.code(PLAYER, &VERIFIER);
    eventually("the page is offered the way", || offered(&gw));
    assert_eq!(browser.login(&code, &VERIFIER).status, 204);
    assert!(gw.stop(), "a stopped gateway exits cleanly");
    gw.restart();
    stub.gateway_moved(gw.port);
    browser.port = gw.port;
    common::central_ready(gw.port);
    let mut asks = browser.copy();
    let answer = std::thread::scope(|both| {
        let asking = both.spawn(|| asks.post("/auth/browser/resume", "{}"));
        std::thread::sleep(Duration::from_millis(250));
        assert_eq!(browser.post("/auth/browser/logout", "{}").status, 204);
        asking.join().unwrap()
    });
    assert_eq!(answer.status, 401, "{}", answer.body);
    assert!(answer.body.is_empty(), "no bearer");
}

/// A bad line: the answer with the next secret never arrives, and then not
/// again. The secret the browser still has goes on working.
#[test]
fn an_answer_that_is_lost_time_and_again_signs_nobody_out() {
    let (_stub, gw, _settings, mut browser) = signed_in("browser_lost");
    let kept = browser.cookie.clone();
    for _ in 0..4 {
        browser.bearer();
        browser.cookie.clone_from(&kept);
    }
    browser.bearer();
    let bearer = browser.bearer();
    assert_eq!(me(&gw, &bearer), 200);
}

/// The gateway's question whether Central offers this is nobody else's wait: a
/// Central that never answers it lets the desktop client in as fast as ever.
#[test]
fn a_question_without_an_answer_delays_no_other_sign_in() {
    let stub = Stub::serve(Duration::ZERO);
    stub.web_play_hangs();
    let began = Instant::now();
    let (gw, _settings) = gateway(&stub, "browser_hangs");
    let bearer = stub_central::linked(&gw, &stub, PLAYER);
    assert_eq!(me(&gw, &bearer), 200);
    assert!(
        began.elapsed() < stub_central::webplay::HANGS,
        "a native sign-in waited {:?}",
        began.elapsed()
    );
    assert!(!offered(&gw));
}

#[test]
fn signing_out_ends_it_here_and_at_central() {
    let (stub, gw, _settings, mut browser) = signed_in("browser_out");
    let bearer = browser.bearer();
    let cookie = browser.cookie.clone();
    assert_eq!(browser.post("/auth/browser/logout", "{}").status, 204);
    assert!(browser.cookie.is_none());
    assert_eq!(me(&gw, &bearer), 401);
    eventually("Central hears of it", || stub.web_ended(PLAYER));
    browser.cookie = cookie;
    assert_eq!(browser.post("/auth/browser/resume", "{}").status, 401);
    // Signing out twice, or never having been in, is the same answer.
    assert_eq!(browser.post("/auth/browser/logout", "{}").status, 204);
}

/// Ended at Central (a sign-out there, a ban, a new password): the gateway
/// hears it as it hears any other end, and the cookie finds nothing.
#[test]
fn a_revocation_ends_a_browsers_session() {
    let (stub, gw, _settings, mut browser) = signed_in("browser_revoked");
    let bearer = browser.bearer();
    stub.web_over(PLAYER);
    stub.revoke(PLAYER);
    stub.push(gw.port);
    eventually("the bearer is dead", || me(&gw, &bearer) == 401);
    let answer = browser.post("/auth/browser/resume", "{}");
    assert_eq!(answer.status, 401);
    assert!(browser.cookie.is_none());
}

/// A gateway that restarted holds no session. The cookie still finds one, once
/// Central says that it stands; while Central cannot say, the page keeps its
/// cookie and asks again.
#[test]
fn a_restarted_gateway_takes_the_browser_back() {
    let (stub, mut gw, _settings, mut browser) = signed_in("browser_restart");
    let bearer = browser.bearer();
    assert!(gw.stop(), "a stopped gateway exits cleanly");
    gw.restart();
    stub.gateway_moved(gw.port);
    browser.port = gw.port;
    common::central_ready(gw.port);
    assert_eq!(me(&gw, &bearer), 401);
    stub.say(Says::Down);
    let answer = browser.post("/auth/browser/resume", "{}");
    assert_eq!(answer.status, 503);
    assert!(browser.cookie.is_some(), "nothing said the session is over");
    stub.say(Says::Good);
    let bearer = browser.bearer();
    assert_eq!(me(&gw, &bearer), 200);
}

/// One browser's session an account: a second sign-in takes the first one's
/// place, as a second desktop client does.
#[test]
fn another_account_in_the_same_browser_is_another_session() {
    let (stub, gw, _settings, mut browser) = signed_in("browser_switch");
    let first = browser.bearer();
    stub.knows(OTHER);
    let code = stub.code(OTHER, &VERIFIER);
    assert_eq!(browser.login(&code, &VERIFIER).status, 204);
    let second = browser.bearer();
    let who = |bearer: &str| http(gw.port, "GET", "/me", Some(bearer), "");
    let (before, after) = (who(&first), who(&second));
    assert_eq!((before.0, after.0), (200, 200));
    assert_ne!(before.1, after.1);
}

/// Until Central serves it nothing is offered, and nothing can be done with it.
#[test]
fn a_central_without_it_offers_nothing() {
    let stub = Stub::serve(Duration::ZERO);
    stub.knows(PLAYER);
    let (gw, _settings) = gateway(&stub, "browser_older");
    let config = http(gw.port, "GET", "/auth/config", None, "").1;
    assert!(config.contains("\"central\":true"), "{config}");
    stub.web_play_asked_after(0);
    assert!(!offered(&gw), "a refusal offers nothing");
    let (asked, _) = stub.web_play_asked();
    let code = stub.code(PLAYER, &VERIFIER);
    let mut browser = Browser::new(gw.port);
    assert_eq!(browser.login(&code, &VERIFIER).status, 503);
    assert!(browser.cookie.is_none());
    assert_eq!(stub.web_play_asked(), (asked, 0), "Central is not asked");
}

/// An address is many people. One of them makes codes up, more than twenty in
/// a row, and everybody else behind it signs in at the first try all the same.
#[test]
fn made_up_codes_shut_no_neighbour_out() {
    let stub = Stub::serve(Duration::from_millis(5));
    let gw = behind_a_proxy(&stub, "browser_neighbour");
    for (shared, other) in [
        ("198.51.100.7", "198.51.100.7"),
        ("2001:db8:1:1::1", "2001:db8:1:2::1"),
    ] {
        for n in 0..24 {
            assert_eq!(made_up(gw.port, shared), Some(401), "the {n}th");
            std::thread::sleep(Duration::from_millis(200));
        }
        let mut player = Browser::behind(gw.port, other);
        let code = stub.code(PLAYER, &VERIFIER);
        assert_eq!(player.login(&code, &VERIFIER).status, 204);
        assert_eq!(me(&gw, &player.bearer()), 200);
    }
    assert_eq!(stub.web_play_asked().1, 0, "Central was never too busy");
}

/// More codes in a second than Central takes: it is asked no more than it
/// answers, and whoever brought no bad code goes first.
#[test]
fn in_a_crowd_a_player_goes_first() {
    let stub = Stub::serve(Duration::from_millis(5));
    let gw = behind_a_proxy(&stub, "browser_crowded");
    let crowd = Crowd::at(gw.port, 4, 20.0, |n| format!("203.0.113.{n}"));
    std::thread::sleep(Duration::from_secs(3));
    for n in 0..5 {
        let mut player = Browser::behind(gw.port, &format!("198.51.100.{n}"));
        let code = stub.code(PLAYER, &VERIFIER);
        assert_eq!(player.login(&code, &VERIFIER).status, 204, "the {n}th");
        std::thread::sleep(Duration::from_millis(300));
    }
    let said = crowd.leaves();
    assert!(said[&429] > said[&401], "{said:?}");
    assert_eq!(stub.web_play_asked().1, 0, "Central was never too busy");
}

/// Strangers with made-up codes, each behind an address of its own.
struct Crowd {
    stop: Arc<AtomicBool>,
    told: Arc<Mutex<BTreeMap<u16, u32>>>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Crowd {
    /// `size` of them, each `a_second` times a second.
    fn at(port: u16, size: u32, a_second: f64, from: impl Fn(u32) -> String) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let told = Arc::new(Mutex::new(BTreeMap::<u16, u32>::new()));
        let pause = Duration::from_secs_f64(1.0 / a_second);
        let threads = (0..size)
            .map(|n| {
                let (stop, told, from) = (Arc::clone(&stop), Arc::clone(&told), from(n));
                std::thread::spawn(move || {
                    while !stop.load(Ordering::Relaxed) {
                        let began = Instant::now();
                        let status = made_up(port, &from).unwrap_or(0);
                        *told.lock().unwrap().entry(status).or_default() += 1;
                        std::thread::sleep(pause.saturating_sub(began.elapsed()));
                    }
                })
            })
            .collect();
        Self {
            stop,
            told,
            threads,
        }
    }

    /// They go, and this is what they were told.
    fn leaves(self) -> BTreeMap<u16, u32> {
        self.stop.store(true, Ordering::Relaxed);
        for thread in self.threads {
            let _ = thread.join();
        }
        let told = self.told.lock().unwrap();
        told.clone()
    }
}

/// What a crowd does to the players who sign in and to a revocation the gateway
/// missed.
struct Seen {
    signed_in: u32,
    at_once: u32,
    slowest: Duration,
    revocation: Duration,
}

/// Twenty players, half a second apart, each coming again as `web/boot.js`
/// does, and then a revocation.
fn twenty_players(stub: &Stub, gw: &Gateway, from: impl Fn(u32) -> String + Sync) -> Seen {
    let native = stub_central::linked(gw, stub, OTHER);
    assert_eq!(me(gw, &native), 200);
    let port = gw.port;
    let came = std::thread::scope(|all| {
        let players: Vec<_> = (0..20)
            .map(|n| {
                let from = &from;
                all.spawn(move || {
                    std::thread::sleep(Duration::from_millis(500) * n);
                    let code = stub.code(PLAYER, &VERIFIER);
                    let mut page = Browser::behind(port, &from(n));
                    let began = Instant::now();
                    for (tries, wait) in [0_u64, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4]
                        .into_iter()
                        .enumerate()
                    {
                        std::thread::sleep(Duration::from_secs(wait));
                        match page.login(&code, &VERIFIER).status {
                            204 => return Some((tries, began.elapsed())),
                            429 => {}
                            status => panic!("a good code was answered {status}"),
                        }
                    }
                    None
                })
            })
            .collect();
        players
            .into_iter()
            .filter_map(|player| player.join().unwrap())
            .collect::<Vec<_>>()
    });
    stub.revoke(OTHER);
    let began = Instant::now();
    stub.nudge(port);
    while me(gw, &native) == 200 && began.elapsed() < Duration::from_secs(45) {
        std::thread::sleep(Duration::from_millis(10));
    }
    Seen {
        signed_in: u32::try_from(came.len()).unwrap(),
        at_once: u32::try_from(came.iter().filter(|(tries, _)| *tries == 0).count()).unwrap(),
        slowest: came.iter().map(|(_, took)| *took).max().unwrap_or_default(),
        revocation: began.elapsed(),
    }
}

/// The address of the nth of a crowd or of the players.
type From<'a> = &'a (dyn Fn(u32) -> String + Sync);

/// Not a test but a measurement, after the reviews of 20.12.2026: strangers
/// with made-up codes against twenty players. The players have addresses of
/// their own, or one they share with a stranger; the strangers stay where they
/// are, or come from a new network every few codes.
///
/// `cargo test -p baylee-gateway --test e2e -- --ignored --nocapture a_crowd`
#[test]
#[ignore = "a measurement of ten minutes"]
fn a_crowd_at_the_door() {
    let own = |n: u32| format!("198.51.100.{n}");
    let shared = |_: u32| "203.0.113.7".to_owned();
    let network = |n: u32| format!("2001:db8:{:x}::1", n + 1);
    let mixed = |n: u32| if n == 0 { shared(0) } else { network(n) };
    let scenes: [(&str, u32, f64, From, From); 10] = [
        ("nobody", 0, 1.0, &network, &own),
        ("24 addresses, 1/s each", 24, 1.0, &network, &own),
        ("192 addresses, 1/s each", 192, 1.0, &network, &own),
        ("384 addresses, 1/s each", 384, 1.0, &network, &own),
        ("384 addresses, 8/min each", 384, 0.133, &network, &own),
        ("a neighbour, 1 in 5 s", 1, 0.2, &shared, &shared),
        ("a neighbour, 1/s", 1, 1.0, &shared, &shared),
        ("a neighbour, 10/s", 1, 10.0, &shared, &shared),
        ("a neighbour, 60/s", 6, 10.0, &shared, &shared),
        ("384 addresses, one the players'", 384, 1.0, &mixed, &shared),
    ];
    for (n, (scene, size, a_second, strangers, players)) in scenes.into_iter().enumerate() {
        let stub = Stub::serve(Duration::from_millis(5));
        let gw = behind_a_proxy(&stub, &format!("browser_crowd_{n}"));
        // Long enough for a neighbour to have brought ten bad codes.
        let crowd = Crowd::at(gw.port, size, a_second, strangers);
        std::thread::sleep(Duration::from_secs(if size < 10 { 12 } else { 6 }));
        let seen = twenty_players(&stub, &gw, players);
        let told = crowd.leaves();
        let (asked, busy) = stub.web_play_asked();
        println!(
            "{scene}: {} of 20 in, {} at once, the slowest after {:.1} s; revocation {} ms; \
             strangers {told:?}; Central asked {asked}, busy {busy}",
            seen.signed_in,
            seen.at_once,
            seen.slowest.as_secs_f64(),
            seen.revocation.as_millis(),
        );
    }
}

/// A gateway that serves a browser's sign-in and reads a caller's address from
/// the server in front of it, as the one in production does.
fn behind_a_proxy(stub: &Stub, label: &str) -> Gateway {
    stub.serves_web_play(true);
    stub.knows(PLAYER);
    stub.knows(OTHER);
    let trusted = [("BAYLEE_TRUSTED_PROXIES", "127.0.0.1".into())];
    let (gw, _settings) = stub_central::gateway_starting_with(stub, label, &trusted);
    common::central_ready(gw.port);
    eventually("the page is offered the way", || offered(&gw));
    gw
}

/// What a code nobody was given is answered, from this address.
fn made_up(port: u16, from: &str) -> Option<u16> {
    let code = baylee_account::Token::generate().unwrap();
    let body = sign_in(&code.hex(), &[1; 32]);
    let origin = format!("http://127.0.0.1:{port}");
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).ok()?;
    write!(
        stream,
        "POST /auth/browser/login HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Forwarded-For: {from}\r\n\
         Origin: {origin}\r\nSec-Fetch-Site: same-origin\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .ok()?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw).ok()?;
    raw.split_whitespace().nth(1)?.parse().ok()
}

/// The cookie opens these three routes and nothing else: every other one still
/// wants the bearer, which is what keeps the wildcard CORS answer harmless.
#[test]
fn no_other_route_reads_the_cookie() {
    let (_stub, gw, _settings, mut browser) = signed_in("browser_only");
    let bearer = browser.bearer();
    let cookie = format!("{COOKIE}={}", browser.cookie.clone().unwrap());
    for path in ["/me", "/decks", "/settings", "/lobby/games", "/lobby/seats"] {
        let (status, _) = common::http_headers(gw.port, "GET", path, &[("Cookie", &cookie)]);
        assert_eq!(status, 401, "{path}");
    }
    let answer = browser.post("/auth/session/renew", "{}");
    assert_eq!(answer.status, 401);
    assert_eq!(me(&gw, &bearer), 200);
    let (_, head) = common::http_headers(
        gw.port,
        "OPTIONS",
        "/auth/browser/resume",
        &[
            ("Origin", "https://elsewhere.example"),
            ("Access-Control-Request-Method", "POST"),
        ],
    );
    assert!(!head.contains("access-control-allow-credentials"), "{head}");
}

/// Not a test: a Central of one's own for a browser by hand, with a page that
/// stands in for baylee.app's. It writes the gateway's settings for
/// `BAYLEE_CENTRAL_CONFIG_FILE` and serves until it is stopped. The page's
/// address is the one a server in front of the gateway gives it, and is opened
/// as `/play/?website=http://127.0.0.1:28795`.
///
/// `BAYLEE_PAGE_ORIGIN=http://127.0.0.1:8088 BAYLEE_STUB_SETTINGS=/tmp/stub.json
/// cargo test -p baylee-gateway --test e2e -- --ignored by_hand`
#[test]
#[ignore = "serves a browser until it is stopped"]
fn a_central_for_a_browser_by_hand() {
    let origin = std::env::var("BAYLEE_PAGE_ORIGIN").expect("BAYLEE_PAGE_ORIGIN");
    let file = std::env::var("BAYLEE_STUB_SETTINGS").expect("BAYLEE_STUB_SETTINGS");
    let stub = Stub::serve_on(28_795, Duration::ZERO);
    stub.serves_web_play(true);
    stub.knows(PLAYER);
    stub.gateway_is_at(&origin);
    let settings = serde_json::json!({
        "endpoint": format!("http://127.0.0.1:{}", stub.port),
        "bridge": baylee_account::Token::generate().unwrap(),
        "origin": origin,
    });
    std::fs::write(file, settings.to_string()).unwrap();
    loop {
        std::thread::park();
    }
}

fn offered(gw: &Gateway) -> bool {
    let config = http(gw.port, "GET", "/auth/config", None, "").1;
    assert!(config.contains("\"web_sign_in\":"), "{config}");
    config.contains("\"web_sign_in\":true")
}

fn eventually(what: &str, so: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !so() {
        assert!(Instant::now() < deadline, "never: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}
