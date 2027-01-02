//! Two friends whose clients do not reach each other talk over the gateways
//! Central names: two real ones, each linked by a token, and the client's own
//! way through their doors (`docs/architecture.md` §"Calls").
#![forbid(unsafe_code)]
use super::{Runtime, common, fresh, ranked, server::Served};
use baylee_account::{
    Account,
    call::{
        CallRequest, CallResponse,
        relay::{Door, Heard, MAX_FRAME, PATH, Side},
    },
    calls::{Entered, Gate, Link},
    social::{ContactAction, SocialRequest},
};
use central_postgres::AccountStore;
use futures_util::{SinkExt as _, StreamExt as _};
use sea_orm::{ConnectionTrait as _, DatabaseConnection, DbBackend, Statement};
use std::{
    net::{SocketAddr, UdpSocket},
    time::{Duration, Instant},
};
use tokio_tungstenite::tungstenite::Message;

const CALL: &str = "019a3d70-0000-7000-8000-00000000ca11";
const WAIT: Duration = Duration::from_secs(5);
/// Longer than a gateway keeps to itself how many calls it relays, and than it
/// takes to hear of what Central ended.
const HEARD_OF: Duration = Duration::from_secs(75);

#[test]
#[ignore = "requires owned PostgreSQL fixture from cargo dev central integration"]
fn two_friends_talk_over_the_gateways_central_names() {
    super::integration(super::Scenario::Calls);
}

fn tag(rt: &Runtime, operator: &DatabaseConnection, name: &str) -> u32 {
    let asked = Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT tag FROM central_identity.accounts WHERE username_key = $1",
        [name.into()],
    );
    let row = rt.block_on(operator.query_one_raw(asked)).unwrap().unwrap();
    u32::try_from(row.try_get::<i32>("", "tag").unwrap()).unwrap()
}

/// One of the two.
struct Friend {
    account: Account,
    link: Link,
    tag: u32,
}

impl Friend {
    fn change(&self, tag: u32, change: ContactAction) {
        self.account
            .social(SocialRequest::Contact { tag, change })
            .unwrap();
    }

    fn doors(&self, conv: &str) -> Vec<Door> {
        let ask = CallRequest::Relay {
            conv: conv.into(),
            call: CALL.into(),
            at: None,
        };
        match self.link.ask(ask).unwrap() {
            CallResponse::Relay { doors } => doors,
            _ => panic!("the gateways"),
        }
    }

    fn gates(&self, conv: &str) -> Vec<Gate> {
        let doors = self.doors(conv).into_iter();
        doors
            .map(|door| self.link.gate(door).expect("a development gateway"))
            .collect()
    }
}

/// One side by UDP.
struct Udp {
    side: Side,
    socket: UdpSocket,
    to: SocketAddr,
}

impl Udp {
    /// Joins, which takes two hellos: an address is believed once it echoed.
    fn new(entered: Entered) -> Self {
        let [to] = entered.udp[..] else {
            panic!("one address in development: {:?}", entered.udp);
        };
        let mut udp = Self {
            side: entered.side,
            socket: UdpSocket::bind("127.0.0.1:0").unwrap(),
            to,
        };
        assert_eq!(udp.hello(WAIT), Some(false));
        assert_eq!(udp.hello(WAIT), Some(true));
        udp
    }

    /// Whether it joined with this hello, if it is answered.
    fn hello(&mut self, wait: Duration) -> Option<bool> {
        let hello = self.side.hello();
        self.socket.send_to(&hello, self.to).unwrap();
        self.socket.set_read_timeout(Some(wait)).unwrap();
        let mut room = [0; MAX_FRAME];
        let length = self.socket.recv(&mut room).ok()?;
        Some(matches!(
            self.side.read(&room[..length]),
            Some(Heard::Joined { .. })
        ))
    }

    fn says(&self, bytes: &[u8]) {
        let mut room = [0; MAX_FRAME];
        let frame = self.side.wrap(bytes, &mut room).unwrap();
        self.socket.send_to(frame, self.to).unwrap();
    }

    fn hears(&mut self, bytes: &[u8]) {
        let mut room = [0; MAX_FRAME];
        self.socket.set_read_timeout(Some(WAIT)).unwrap();
        let length = self.socket.recv(&mut room).unwrap();
        let heard = self.side.read(&room[..length]);
        assert_eq!(heard, Some(Heard::Packet(bytes)));
    }
}

/// Another by the gateway's web socket.
struct Web {
    side: Side,
    socket: common::Socket,
}

impl Web {
    async fn new(gate: &Gate, entered: Entered) -> Self {
        let socket = common::dial(&gate.tunnel()).await.expect("the tunnel");
        let side = entered.side;
        let mut web = Self { side, socket };
        // Two hellos as by UDP, so that a copy of the first opens nothing.
        assert!(!web.hello().await);
        assert!(web.hello().await);
        web
    }

    /// Whether it joined with this hello.
    async fn hello(&mut self) -> bool {
        let hello = self.side.hello();
        self.send(&hello).await;
        let answer = self.next().await;
        let heard = self.side.read(&answer).expect("an answer");
        matches!(heard, Heard::Joined { .. })
    }

    async fn send(&mut self, frame: &[u8]) {
        let message = Message::Binary(frame.to_vec().into());
        self.socket.send(message).await.unwrap();
    }

    async fn says(&mut self, bytes: &[u8]) {
        let mut room = [0; MAX_FRAME];
        let frame = self.side.wrap(bytes, &mut room).unwrap().to_vec();
        self.send(&frame).await;
    }

    async fn next(&mut self) -> Vec<u8> {
        let next = tokio::time::timeout(WAIT, self.socket.next());
        match next.await.expect("an answer in time") {
            Some(Ok(Message::Binary(frame))) => frame.to_vec(),
            other => panic!("no frame: {other:?}"),
        }
    }

    async fn hears(&mut self, bytes: &[u8]) {
        let frame = self.next().await;
        assert_eq!(self.side.read(&frame), Some(Heard::Packet(bytes)));
    }
}

/// What the gateway says to somebody who shows `body`.
fn shown(origin: &str, body: &str) -> u16 {
    let port = origin.rsplit(':').next().unwrap().parse().unwrap();
    common::http(port, "POST", PATH, None, body).0
}

fn body(ticket: &str) -> String {
    serde_json::json!({ "ticket": ticket }).to_string()
}

/// A ticket opens the door it was written for, whole, and no other.
fn only_its_own_door(doors: &[Door]) {
    let [one, two] = doors else { panic!("two") };
    assert_eq!(shown(&one.gateway, &body(two.ticket.expose())), 401);
    assert_eq!(shown(&two.gateway, &body(one.ticket.expose())), 401);
    let good = one.ticket.expose();
    for at in [0, good.len() / 2, good.len() - 20] {
        let other = if good.as_bytes()[at] == b'A' {
            "B"
        } else {
            "A"
        };
        let mut changed = good.to_owned();
        changed.replace_range(at..=at, other);
        assert_eq!(shown(&one.gateway, &body(&changed)), 401, "{at}");
    }
    assert_eq!(shown(&one.gateway, "{}"), 400);
    assert_eq!(shown(&one.gateway, &body(&"A".repeat(5_000))), 413);
    // The tunnel takes a WebSocket and no credential.
    let port = one.gateway.rsplit(':').next().unwrap().parse().unwrap();
    assert_eq!(common::http(port, "GET", PATH, None, "").0, 400);
    let named = format!("{PATH}?ticket={good}");
    assert_eq!(common::http(port, "GET", &named, None, "").0, 400);
    assert_eq!(common::http(port, "GET", PATH, Some(good), "").0, 400);
}

pub(super) fn run(
    rt: &Runtime,
    served: &Served,
    store: &AccountStore,
    operator: &DatabaseConnection,
) {
    let names = ["calls_one", "calls_two"];
    let accounts = names
        .map(|name| fresh::register(rt, &served.service, &served.endpoint, name, fresh::DOCUMENT));
    let gateways = names.map(|name| ranked::registered(rt, served, store, operator, name, true));
    let tags = names.map(|name| tag(rt, operator, name));
    let mut friends = accounts.into_iter().zip(tags).map(|(account, tag)| Friend {
        link: account.call_link().expect("signed in"),
        account,
        tag,
    });
    let [alice, bob] = [(); 2].map(|()| friends.next().unwrap());
    alice.change(bob.tag, ContactAction::Request);
    bob.change(alice.tag, ContactAction::Accept);
    let (low, high) = (alice.tag.min(bob.tag), alice.tag.max(bob.tag));
    let conv = format!("dm:{low:04x}:{high:04x}");

    // Each gateway said by itself that it relays.
    let until = Instant::now() + HEARD_OF;
    while alice.doors(&conv).len() < 2 {
        assert!(Instant::now() < until, "Central names no two gateways");
        std::thread::sleep(Duration::from_millis(500));
    }
    only_its_own_door(&alice.doors(&conv));
    let [of_alice, of_bob] = [&alice, &bob].map(|friend| friend.gates(&conv));
    let named = |gates: &[Gate]| -> Vec<String> {
        gates.iter().map(|gate| gate.origin().to_owned()).collect()
    };
    assert_eq!(named(&of_alice), named(&of_bob), "the same for both");
    for gateway in &gateways {
        assert!(named(&of_alice).contains(&gateway.origin));
    }

    // By UDP at the first, and by the web socket at the second.
    let mut one = Udp::new(of_alice[0].enter(None).unwrap());
    let mut other = Udp::new(of_bob[0].enter(None).unwrap());
    one.says(b"\x80over the first");
    other.hears(b"\x80over the first");
    other.says(b"\x80and back");
    one.hears(b"\x80and back");
    rt.block_on(async {
        let mut one = Web::new(&of_alice[1], of_alice[1].enter(None).unwrap()).await;
        let mut other = Web::new(&of_bob[1], of_bob[1].enter(None).unwrap()).await;
        one.says(b"\x80over the second").await;
        other.hears(b"\x80over the second").await;
        other.says(b"\x80and back").await;
        one.hears(b"\x80and back").await;
    });

    // The friendship ends, and with it the call and what its tickets open.
    alice.change(bob.tag, ContactAction::Remove);
    let until = Instant::now() + HEARD_OF;
    while one.hello(Duration::from_millis(500)).is_some() {
        assert!(Instant::now() < until, "the place outlives the friendship");
        std::thread::sleep(Duration::from_secs(1));
    }
    assert!(other.hello(Duration::from_millis(500)).is_none());
    assert!(of_alice[0].enter(None).is_err() && of_bob[0].enter(None).is_err());
}
