//! What a place at a relay does with answers, in simulated time, and a tunnel
//! that never stops.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};

use central_api::SignedToken;
use central_api::call::relay::{CONTROL, Frame, Key, Said, answer};

use super::*;

const NUMBER: u64 = 7;
/// Half the way to the relay and back.
const WAY: Duration = Duration::from_millis(20);

fn ticket() -> SignedToken {
    SignedToken::try_from("a.b.c".to_owned()).unwrap()
}

fn seat(number: u64, udp: Vec<SocketAddr>) -> Seat {
    Seat {
        number,
        side: Side::new(number, &ticket()),
        udp,
    }
}

/// A gateway nobody has to ask.
fn door() -> Door {
    Door {
        gateway: "https://one.example".into(),
        enter: Arc::new(|_| panic!("nobody asks")),
        dig: Arc::new(|| Err(Closed)),
    }
}

/// At a place there, from `now` on.
fn seated(door: Door, udp: Vec<SocketAddr>, now: Instant) -> Relay {
    let (to, _came) = mpsc::channel();
    let mut relay = Relay::new(door, true, now, (to, Arc::default()));
    relay.entered(now, Some(seat(NUMBER, udp)));
    relay
}

fn at(last: u8) -> SocketAddr {
    SocketAddr::from(([192, 0, 2, last], 3478))
}

/// What a gateway's does with a hello: it wants to hear an echo from where the
/// hello comes, and takes none a second time.
struct Server {
    key: Key,
    counter: u64,
    side: Option<SocketAddr>,
}

impl Server {
    fn hear(&mut self, hello: &[u8; CONTROL], from: SocketAddr) -> Option<[u8; CONTROL]> {
        let Some(Frame::Hello(NUMBER, hello)) = Frame::read(hello) else {
            panic!("no hello");
        };
        let said: Said = hello.proven(&self.key).unwrap();
        let SocketAddr::V4(ip) = from else {
            panic!("no such address");
        };
        let echo = [ip.ip().octets()[3]; 8];
        if said.counter <= self.counter {
            return None;
        }
        let joined = said.echo == echo;
        if joined {
            self.counter = said.counter;
            self.side = Some(from);
        }
        let told = (joined, Some(from));
        Some(answer(&self.key, NUMBER, said, told, echo))
    }
}

enum Goes {
    Hello([u8; CONTROL], SocketAddr),
    Answer([u8; CONTROL]),
}

/// Says hello for a minute, while somebody on the way sends a copy of each
/// from elsewhere, so much faster, and passes on what that was answered.
fn minute(ahead: Option<Duration>) -> (Server, Relay, Vec<Instant>) {
    let (own, other) = (at(1), at(66));
    let begun = Instant::now();
    let mut relay = seated(door(), vec![at(9)], begun);
    let mut server = Server {
        key: Key::new(&ticket()),
        counter: 0,
        side: None,
    };
    let mut post: BTreeMap<(Instant, u32), Goes> = BTreeMap::new();
    let (mut count, mut moved) = (0, Vec::new());
    for step in 0..60_000 {
        let now = begun + Duration::from_millis(step);
        let mut post_it = |when, what| {
            count += 1;
            post.insert((when, count), what);
        };
        // The way is there before anybody listens in.
        let ahead = ahead.filter(|_| step > 1_000);
        relay.tick(now, &[own], |from, to, hello| {
            assert_eq!((from, to), (own, at(9)));
            let hello = hello.try_into().unwrap();
            post_it(now + WAY, Goes::Hello(hello, own));
            if let Some(ahead) = ahead {
                post_it(now + WAY.saturating_sub(ahead), Goes::Hello(hello, other));
            }
        });
        while let Some(next) = post.first_entry().filter(|next| next.key().0 <= now) {
            match next.remove() {
                Goes::Hello(hello, from) => {
                    let before = server.side;
                    if let Some(back) = server.hear(&hello, from) {
                        count += 1;
                        post.insert((now + WAY, count), Goes::Answer(back));
                    }
                    if server.side != before {
                        moved.push(now);
                    }
                }
                Goes::Answer(frame) => {
                    relay.read(now, own, &frame);
                    // Nobody is ever told that this end is there.
                    assert!(relay.outside.is_none_or(|(_, seen)| seen == own));
                }
            }
        }
    }
    (server, relay, moved)
}

#[test]
fn a_place_is_taken_at_once() {
    let (server, relay, moved) = minute(None);
    assert!(relay.joined());
    assert_eq!((server.side, moved.len()), (Some(at(1)), 1));
    // About one each five seconds, and the two at the beginning.
    assert!((12..=15).contains(&server.counter), "{}", server.counter);
}

#[test]
fn a_faster_copy_does_not_move_a_place() {
    for ahead in [1, 2, 5, 10, 19] {
        let (server, relay, moved) = minute(Some(Duration::from_millis(ahead)));
        assert_eq!((server.side, moved.len()), (Some(at(1)), 1), "{ahead} ms");
        assert!(relay.outside.is_some());
    }
}

/// Brings frames without a pause.
struct Flood(Arc<AtomicUsize>, Arc<AtomicBool>);

impl Tunnel for Flood {
    fn send(&mut self, _: &[u8]) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }

    fn heard(&mut self) -> Result<Option<Vec<u8>>, Closed> {
        Ok(Some(vec![0; 20]))
    }
}

impl Drop for Flood {
    fn drop(&mut self) {
        self.1.store(true, Ordering::Relaxed);
    }
}

#[test]
fn a_tunnel_that_never_stops_still_sends_and_ends() {
    let (sent, over) = (Arc::<AtomicUsize>::default(), Arc::<AtomicBool>::default());
    // Only the running tunnel says that it is over, not what opens it.
    let parts = (sent.clone(), over.clone());
    let dig: Dig = Arc::new(move || Ok(Box::new(Flood(parts.0.clone(), parts.1.clone()))));
    let (to, came) = mpsc::channel();
    let now = Instant::now();
    let door = Door { dig, ..door() };
    let mut relay = Relay::new(door, true, now, (to, Arc::default()));
    relay.entered(now, Some(seat(NUMBER, Vec::new())));
    relay.tick(now, &[], |_, _, _| panic!("no datagrams"));
    for _ in 0..20 {
        relay.send(&[200; 30], |_, _, _| panic!("no datagrams"));
    }
    let until = Instant::now() + Duration::from_secs(10);
    while sent.load(Ordering::Relaxed) < 21 {
        assert!(Instant::now() < until, "nothing is sent");
        let _ = came.try_recv();
        std::thread::sleep(Duration::from_millis(1));
    }
    drop(relay);
    while !over.load(Ordering::Relaxed) {
        assert!(Instant::now() < until, "nobody ends it");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Says hello for a minute over a way that takes `slow`, and counts for how
/// many milliseconds the server had this end elsewhere. Somebody on that way
/// sends a copy of each hello from elsewhere at once and passes on at once
/// what that was answered. `lost` names the hellos that do not arrive
/// themselves; with `hurried` the line looks for a way all the time.
fn elsewhere(slow: Duration, lost: impl Fn(u32) -> bool, hurried: bool) -> u32 {
    let (own, other) = (at(1), at(66));
    let begun = Instant::now();
    let mut relay = seated(door(), vec![at(9)], begun);
    let mut server = Server {
        key: Key::new(&ticket()),
        counter: 0,
        side: None,
    };
    let mut post: Vec<(Instant, Goes)> = Vec::new();
    let (mut said, mut away) = (0, 0);
    for step in 0..60_000 {
        let now = begun + Duration::from_millis(step);
        // The place is there before anybody listens in.
        let heard = step > 5_000;
        if hurried && heard {
            relay.hurry(now);
        }
        relay.tick(now, &[own], |_, _, hello| {
            let hello = hello.try_into().unwrap();
            if heard {
                post.push((now, Goes::Hello(hello, other)));
                said += 1;
            }
            if !heard || !lost(said) {
                post.push((now + slow, Goes::Hello(hello, own)));
            }
        });
        while let Some(next) = post.iter().position(|(when, _)| *when <= now) {
            match post.remove(next).1 {
                Goes::Hello(hello, from) => {
                    if let Some(back) = server.hear(&hello, from) {
                        post.push((now, Goes::Answer(back)));
                    }
                }
                Goes::Answer(frame) => {
                    relay.read(now, own, &frame);
                }
            }
        }
        away += u32::from(server.side == Some(other));
    }
    assert!(relay.joined());
    away
}

/// The answer to a hello may take up to a second, whatever a copy of it was
/// answered before.
#[test]
fn a_slow_way_keeps_its_place() {
    for slow in [1, 200, 240, 260, 300, 400, 600, 900] {
        for hurried in [false, true] {
            let away = elsewhere(Duration::from_millis(slow), |_| false, hurried);
            assert_eq!(away, 0, "{slow} ms, hurried {hurried}");
        }
    }
}

/// Of four hellos in a row one has to arrive, whichever it is.
#[test]
fn a_lost_hello_keeps_its_place() {
    for slow in [1, 300, 600, 900] {
        for arrives in 0..4 {
            for hurried in [false, true] {
                let lost = |said| said % 4 != arrives;
                let away = elsewhere(Duration::from_millis(slow), lost, hurried);
                assert_eq!(away, 0, "{slow} ms, {arrives}, hurried {hurried}");
            }
        }
    }
}

/// From a network it knows to be new a place is taken as quickly as the first
/// time, and an answer that is still out over the old one changes nothing.
#[test]
fn a_new_network_is_joined_at_once() {
    let (old, new) = (at(1), at(2));
    let begun = Instant::now();
    let mut relay = seated(door(), vec![at(9)], begun);
    let mut server = Server {
        key: Key::new(&ticket()),
        counter: 0,
        side: None,
    };
    let mut say = |relay: &mut Relay, now, from| {
        let mut back = None;
        relay.tick(now, &[from], |_, _, hello| {
            back = server.hear(hello.try_into().unwrap(), from);
        });
        back
    };
    for _ in 0..2 {
        let back = say(&mut relay, begun, old).unwrap();
        relay.read(begun, old, &back);
    }
    assert!(relay.joined());
    let now = begun + HELLO_EVERY;
    let late = say(&mut relay, now, old).unwrap();
    relay.anew(now);
    let again = say(&mut relay, now, new).unwrap();
    relay.read(now, new, &again);
    relay.read(now, new, &late);
    let back = say(&mut relay, now, new).expect("a second hello at once");
    relay.read(now, new, &back);
    assert_eq!(relay.outside, Some((new, new)));
    assert_eq!(server.side, Some(new));
}

/// Both ends mean the same gateway by the same two addresses, whatever its
/// place among those they were named, and no two gateways share one.
#[test]
fn a_gateway_is_known_by_the_same_ends_on_both_sides() {
    let ends = |gateway: &str, first| {
        let door = Door {
            gateway: gateway.into(),
            ..door()
        };
        let (to, _came) = mpsc::channel();
        let relay = Relay::new(door, first, Instant::now(), (to, Arc::default()));
        assert!(is_a_name(relay.own) && is_a_name(relay.other));
        (relay.own, relay.other)
    };
    let (own, other) = ends("https://one.example", true);
    assert_eq!(ends("https://one.example", false), (other, own));
    let (own_too, other_too) = ends("https://two.example", true);
    let all = BTreeSet::from([own, other, own_too, other_too]);
    assert_eq!(all.len(), 4);
}

/// Where no datagram is answered the tunnel is dug after two seconds, and the
/// gateway is given up after the third way.
#[test]
fn a_silent_gateway_is_left_soon() {
    let begun = Instant::now();
    let dug = Arc::<AtomicUsize>::default();
    let count = dug.clone();
    let dig: Dig = Arc::new(move || {
        count.fetch_add(1, Ordering::Relaxed);
        Err(Closed)
    });
    let there = vec![at(9), "[2001:db8:1::9]:3478".parse().unwrap()];
    let mut relay = seated(Door { dig, ..door() }, there, begun);
    let sockets = [at(1), "[2001:db8:1::1]:4000".parse().unwrap()];
    let (mut kinds, mut vain) = (Vec::new(), None);
    for step in 0..6_000 {
        let now = begun + Duration::from_millis(step);
        relay.tick(now, &sockets, |_, to, _| kinds.push((step, to.is_ipv6())));
        if relay.is_vain() {
            vain.get_or_insert(step);
        }
    }
    let first = |new| kinds.iter().find(|(_, kind)| *kind == new).unwrap().0;
    assert_eq!(first(false), 0);
    assert!((1_000..1_500).contains(&first(true)), "{kinds:?}");
    let vain = vain.expect("it is given up");
    assert!((3_000..4_000).contains(&vain), "{vain}");
    let until = Instant::now() + Duration::from_secs(10);
    while dug.load(Ordering::Relaxed) == 0 {
        assert!(Instant::now() < until, "no tunnel");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// A later word for the same place changes nothing of it; another place begins
/// anew. A gateway that gives none is given up unless there is one.
#[test]
fn a_place_is_prolonged_or_replaced() {
    let now = Instant::now();
    let hello = |relay: &mut Relay, now| {
        let mut said = None;
        relay.tick(now, &[at(1)], |_, _, hello| {
            let Some(Frame::Hello(number, _)) = Frame::read(hello) else {
                panic!("no hello");
            };
            said = Some((number, hello[9..17].to_vec()));
        });
        said.expect("a hello")
    };
    let mut relay = seated(door(), vec![at(9)], now);
    assert_eq!(
        hello(&mut relay, now),
        (NUMBER, vec![0, 0, 0, 0, 0, 0, 0, 1])
    );
    for (step, again) in [Some(seat(NUMBER, vec![at(9)])), None]
        .into_iter()
        .enumerate()
    {
        let step = u8::try_from(step).unwrap();
        relay.entered(now, again);
        assert!(!relay.is_vain());
        let now = now + HELLO_RETRY * u32::from(step + 1);
        assert_eq!(
            hello(&mut relay, now),
            (NUMBER, vec![0, 0, 0, 0, 0, 0, 0, step + 2])
        );
    }
    relay.entered(now, Some(seat(NUMBER + 1, vec![at(9)])));
    assert_eq!(
        hello(&mut relay, now),
        (NUMBER + 1, vec![0, 0, 0, 0, 0, 0, 0, 1])
    );
    let (to, _came) = mpsc::channel();
    let mut refused = Relay::new(door(), true, now, (to, Arc::default()));
    refused.entered(now, None);
    assert!(refused.is_vain() && refused.asks().is_none());
}
