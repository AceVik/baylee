//! What a place at the relay does with answers, in simulated time, and a
//! tunnel that never stops.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use central_api::Token;
use central_api::call::relay::{CONTROL, Frame, Key, Said, answer};

use super::*;

const NUMBER: u64 = 7;
/// Half the way to the relay and back.
const WAY: Duration = Duration::from_millis(20);

fn secret() -> Token {
    Token::from_hex(&"5".repeat(64)).unwrap()
}

fn place() -> Place {
    Place {
        udp: vec![at(9)],
        socket: "/call".into(),
        number: NUMBER,
        secret: secret(),
        join_seconds: 60,
    }
}

fn at(last: u8) -> SocketAddr {
    SocketAddr::from(([192, 0, 2, last], 3478))
}

/// What Central's does with a hello: it wants to hear an echo from where the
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
    let (to, _came) = mpsc::channel();
    let mut relay = Relay::new(place(), None, true, begun, (to, Arc::default()));
    let mut server = Server {
        key: Key::new(&secret()),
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
    let dig: Dig = Arc::new(move |_| Ok(Box::new(Flood(parts.0.clone(), parts.1.clone()))));
    let (to, came) = mpsc::channel();
    let mut place = place();
    place.udp.clear();
    let now = Instant::now();
    let mut relay = Relay::new(place, Some(dig), true, now, (to, Arc::default()));
    assert!(relay.tick(now, &[], |_, _, _| panic!("no datagrams")));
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
