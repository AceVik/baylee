//! What a gateway makes of tickets that are not the one it should be, and where
//! it receives calls when nobody said.

use super::*;
use central_api::SignedToken;
use central_crypto::jwt::{
    CALL_SECONDS, CallClaims, Claims, GatewayClaims, KeySet, LEEWAY_SECONDS, Purpose,
    RevocationClaims, SigningKey,
};
use zeroize::Zeroizing;

const CENTRAL: &str = "https://central.example";
const HERE: &str = "https://gateway.example";
const NOW: i64 = 1_800_000_000;
/// The two who talk, and somebody else.
const ONE: u8 = 4;
const OTHER: u8 = 5;
const THIRD: u8 = 6;

fn key(seed: u8) -> SigningKey {
    SigningKey::from_seed(&Zeroizing::new([seed; 32]))
}

fn trust() -> Trust {
    let trust = Trust::new(CENTRAL.into(), vec![HERE.into()]);
    trust.set_keys(KeySet::new(vec![key(1).public().clone()]).unwrap(), NOW);
    trust.caught_up();
    trust
}

fn calls(var: &[(&str, &str)]) -> Result<Calls, String> {
    Calls::from_env(|name| {
        let (_, value) = var.iter().find(|(given, _)| *given == name)?;
        Some((*value).to_owned())
    })
}

/// A gateway that passes calls on.
fn open() -> Calls {
    let calls = calls(&[]).unwrap();
    calls.relay.allow(2);
    calls
}

fn named(byte: u8) -> String {
    format!("{byte:02x}").repeat(16)
}

/// For one of two sides in the call `room`; its `sid` is the side's own byte.
fn claims(room: u8, sides: [u8; 2], side: u8) -> CallClaims {
    CallClaims {
        iss: CENTRAL.into(),
        aud: HERE.into(),
        sid: named(sides[usize::from(side)]),
        jti: named(0xa0 + side),
        iat: NOW,
        nbf: NOW,
        exp: NOW + CALL_SECONDS,
        room: named(room),
        sides: sides.map(named),
        side,
        rate: RATE,
    }
}

fn signed(claims: &impl Claims) -> SignedToken {
    SignedToken::new(key(1).sign(claims).unwrap()).unwrap()
}

fn ask(ticket: SignedToken) -> Ask {
    Ask {
        ticket,
        number: None,
    }
}

fn seat_at(calls: &Calls, trust: &Trust, ticket: SignedToken, now: i64) -> Result<Place, Turned> {
    calls.seat(trust, &ask(ticket), (Instant::now(), now))
}

fn seat(calls: &Calls, trust: &Trust, claims: &CallClaims) -> Result<Place, Turned> {
    seat_at(calls, trust, signed(claims), NOW)
}

const REFUSED: Turned = Turned::Ticket(Refused::Token);

#[test]
fn a_ticket_shown_again_gives_the_same_place() {
    let (calls, trust) = (open(), trust());
    let ticket = claims(1, [ONE, OTHER], 0);
    let first = seat(&calls, &trust, &ticket).unwrap();
    assert!(first.seconds <= CALL_SECONDS.unsigned_abs());
    for _ in 0..3 {
        let again = seat(&calls, &trust, &ticket).unwrap();
        assert_eq!(again.number, first.number);
    }
    let other = seat(&calls, &trust, &claims(1, [ONE, OTHER], 1)).unwrap();
    assert_ne!(other.number, first.number);
    assert_eq!(calls.sums().rooms, 1, "both are in one call");
}

#[test]
fn a_ticket_is_good_at_the_gateway_it_names_and_while_it_lasts() {
    let (calls, trust) = (open(), trust());
    let good = claims(1, [ONE, OTHER], 0);
    let refused = |change: fn(&mut CallClaims)| {
        let mut claims = good.clone();
        change(&mut claims);
        seat(&calls, &trust, &claims).err()
    };
    assert_eq!(
        refused(|ticket| ticket.aud = "https://other.example".into()),
        Some(REFUSED)
    );
    assert_eq!(
        refused(|ticket| ticket.iss = "https://central.other.example".into()),
        Some(REFUSED)
    );
    let past = NOW + CALL_SECONDS + LEEWAY_SECONDS + 1;
    assert_eq!(
        seat_at(&calls, &trust, signed(&good), past).err(),
        Some(REFUSED)
    );
    let before = NOW - LEEWAY_SECONDS - 1;
    assert_eq!(
        seat_at(&calls, &trust, signed(&good), before).err(),
        Some(REFUSED)
    );
    assert_eq!(calls.sums().rooms, 0);
}

/// Every letter counts, and one of another key's is not even read.
#[test]
fn a_changed_ticket_gives_no_place() {
    let (calls, trust) = (open(), trust());
    let good = signed(&claims(1, [ONE, OTHER], 0));
    for at in (0..good.expose().len()).step_by(7) {
        let mut text = good.expose().to_owned();
        let other = if text.as_bytes()[at] == b'A' {
            "B"
        } else {
            "A"
        };
        if &text[at..=at] == "." {
            continue;
        }
        text.replace_range(at..=at, other);
        let Ok(ticket) = SignedToken::new(Zeroizing::new(text)) else {
            continue;
        };
        assert!(seat_at(&calls, &trust, ticket, NOW).is_err(), "{at}");
    }
    let foreign = key(2).sign(&claims(1, [ONE, OTHER], 0)).unwrap();
    let foreign = SignedToken::new(foreign).unwrap();
    assert_eq!(
        seat_at(&calls, &trust, foreign, NOW).err(),
        Some(Turned::Ticket(Refused::UnknownKey))
    );
    assert_eq!(calls.sums().rooms, 0);
}

/// What signs somebody in gives no place, and a ticket signs nobody in.
#[test]
fn a_ticket_and_a_sign_in_are_two_things() {
    let (calls, trust) = (open(), trust());
    let sign_in = GatewayClaims {
        iss: CENTRAL.into(),
        aud: HERE.into(),
        sub: "018f0000-0000-7000-8000-000000000001".into(),
        sid: named(ONE),
        jti: named(0xa9),
        iat: NOW,
        nbf: NOW,
        exp: NOW + 60,
        purpose: Purpose::Admit,
        ranked_match: None,
        ranked_generation: None,
        act: None,
        order: None,
        name: None,
        tag: None,
        legacy_id: None,
        legacy_deck_source: None,
        terms: None,
    };
    let sign_in = signed(&sign_in);
    assert!(trust.gateway_token(sign_in.expose(), NOW).is_ok());
    assert_eq!(seat_at(&calls, &trust, sign_in, NOW).err(), Some(REFUSED));
    let ticket = signed(&claims(1, [ONE, OTHER], 0));
    assert_eq!(
        trust.gateway_token(ticket.expose(), NOW).err(),
        Some(Refused::Token)
    );
}

/// Central makes the call's name from the two who talk, so a third one's good
/// ticket is for another call, whatever place it asks for. A ticket for a third
/// side is none at all: `central_crypto` neither signs nor reads it.
#[test]
fn a_third_side_gets_into_no_call() {
    let (calls, trust) = (open(), trust());
    let both = [ONE, OTHER];
    let of = |side| seat(&calls, &trust, &claims(1, both, side)).unwrap().number;
    let places = [0, 1].map(of);
    for number in places {
        let asks = Ask {
            ticket: signed(&claims(2, [THIRD, OTHER], 0)),
            number: Some(number),
        };
        let now = (Instant::now(), NOW);
        let place = calls.seat(&trust, &asks, now).unwrap();
        assert!(!places.contains(&place.number));
    }
    assert_eq!([0, 1].map(of), places, "nobody was moved");
    assert_eq!(calls.sums().rooms, 2);
    for side in [2, 255] {
        let mut third = claims(1, both, 0);
        third.side = side;
        assert!(key(1).sign(&third).is_err());
    }
}

/// A revocation ends the call of who it names, and its ticket is good for
/// nothing afterwards.
#[test]
fn a_revocation_ends_the_call_and_its_ticket() {
    let (calls, trust) = (open(), trust());
    let both = [ONE, OTHER];
    let gone = claims(1, both, 0);
    seat(&calls, &trust, &gone).unwrap();
    seat(&calls, &trust, &claims(2, [OTHER, THIRD], 1)).unwrap();
    let message = RevocationClaims {
        iss: CENTRAL.into(),
        aud: HERE.into(),
        jti: named(0xb0),
        iat: NOW,
        nbf: NOW,
        exp: NOW + 60,
        from: 1,
        seq: 1,
        sids: vec![named(ONE)],
    };
    let applied = trust.pushed(signed(&message).expose(), NOW).unwrap();
    calls.ended(&applied.sids);
    assert_eq!(calls.sums().rooms, 1, "the other call goes on");
    assert_eq!(
        seat(&calls, &trust, &gone).err(),
        Some(Turned::Ticket(Refused::Revoked))
    );
}

/// Where nobody can say whom a revocation named, every call ends, and there is
/// room again a moment later.
#[tokio::test]
async fn every_call_ends_with_central_s_word_for_them() {
    let (calls, trust) = (calls(&[]).unwrap(), trust());
    let ticket = claims(1, [ONE, OTHER], 0);
    calls.tend(2, Some(Setting::default())).await;
    seat(&calls, &trust, &ticket).unwrap();
    calls.end_all();
    assert_eq!(calls.sums().rooms, 0);
    assert!(seat(&calls, &trust, &ticket).is_err());
    assert!(!calls.tend(2, None).await);
    assert!(seat(&calls, &trust, &ticket).is_ok());
}

#[test]
fn who_cannot_be_checked_or_has_no_room_is_told_to_wait() {
    let ticket = claims(1, [ONE, OTHER], 0);
    let early = Trust::new(CENTRAL.into(), vec![HERE.into()]);
    let wait = seat(&open(), &early, &ticket).err().unwrap();
    assert_eq!(wait.status(), StatusCode::SERVICE_UNAVAILABLE);
    let off = calls(&[]).unwrap();
    let wait = seat(&off, &trust(), &ticket).err().unwrap();
    assert_eq!(wait.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(REFUSED.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn the_operator_s_word_for_udp_is_read_whole_or_refused() {
    let found = vec![SocketAddr::from(([192, 0, 2, 7], 28_766))];
    let setting = |var: &[(&str, &str)]| Ok::<_, String>(calls(var)?.udp.setting(|| found.clone()));
    let at = |all: &[&str]| all.iter().map(|at| at.parse().unwrap()).collect::<Vec<_>>();

    let usual = setting(&[]).unwrap();
    assert_eq!((usual.listen, usual.public), (found.clone(), vec![]));
    assert_eq!(setting(&[(UDP, " ")]).unwrap().listen, found);
    let none = setting(&[(UDP, "off"), (UDP_PUBLIC, "198.51.100.7:3478")]).unwrap();
    assert_eq!(none, Setting::default());
    let two = setting(&[(UDP, "192.0.2.8:3478, [2001:db8::8]:3478")]).unwrap();
    assert_eq!(two.listen, at(&["192.0.2.8:3478", "[2001:db8::8]:3478"]));
    let public = setting(&[(UDP_PUBLIC, "198.51.100.7:3478")]).unwrap();
    assert_eq!(public.listen, found);
    assert_eq!(public.public, at(&["198.51.100.7:3478"]));

    for (name, value) in [
        (UDP, "on"),
        (UDP, "3478"),
        (UDP, "0.0.0.0:3478"),
        (UDP, "192.0.2.8"),
        (UDP, "192.0.2.8:3478,"),
        (UDP, "192.0.2.8:3478,192.0.2.8:3478"),
        (UDP, "relay.example:3478"),
        (UDP_PUBLIC, "198.51.100.7:0"),
        (UDP_PUBLIC, "0.0.0.0:3478"),
        (UDP_PUBLIC, "off"),
    ] {
        assert!(calls(&[(name, value)]).is_err(), "{name}={value}");
    }
}

#[test]
fn a_gateway_receives_where_it_is_bound_or_reached() {
    let bound: IpAddr = "192.0.2.8".parse().unwrap();
    let all = IpAddr::from(Ipv4Addr::UNSPECIFIED);
    let inside = IpAddr::from(Ipv4Addr::LOCALHOST);
    assert_eq!(here(bound, 9, false), [SocketAddr::new(bound, 9)]);
    for bind in [all, inside] {
        // In development nobody else is asked in.
        assert_eq!(here(bind, 9, true), [SocketAddr::new(inside, 9)]);
        let found = here(bind, 9, false);
        assert!(found.len() <= 2);
        for at in found {
            assert_eq!(at.port(), 9);
            assert!(!at.ip().is_loopback() && !at.ip().is_unspecified());
        }
    }
}

/// The switch opens and closes the port; an address that is away for a moment
/// leaves it as it was.
#[tokio::test]
async fn the_relay_follows_the_settings() {
    let calls = calls(&[]).unwrap();
    let free = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let at = free.local_addr().unwrap();
    drop(free);
    let there = Setting {
        listen: vec![at],
        public: Vec::new(),
    };
    let bound = |calls: &Calls| {
        let running = calls.running.read();
        running.as_ref().map(|(_, running)| running.bound())
    };
    assert!(!calls.tend(0, None).await);
    assert!(calls.tend(3, Some(there.clone())).await, "it began");
    assert_eq!((bound(&calls), calls.sums().allowed), (Some(1), 3));
    assert!(!calls.tend(4, None).await);
    assert!(!calls.tend(4, Some(there)).await);
    assert!(!calls.tend(4, Some(Setting::default())).await);
    assert_eq!((bound(&calls), calls.sums().allowed), (Some(1), 4));
    assert!(calls.tend(0, None).await, "it stopped");
    assert_eq!((bound(&calls), calls.sums().allowed), (None, 0));
    UdpSocket::bind(at).expect("the port is free again");
}

/// Where the client looks for it, and where the API's pages say it is.
#[test]
fn the_routes_are_where_central_says() {
    assert_eq!(central_api::call::relay::PATH, "/call/relay");
}
