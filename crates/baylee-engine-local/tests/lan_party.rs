//! A LAN party with everything real but the screens: the party program over
//! sockets, this engine as its child process, and a host and a guest who play.

use baylee_engine::choice::PlayerAction;
use baylee_party_guest::{Connection, Inside, enter, prove};
use baylee_party_trust::{HostId, JoinCode};
use baylee_party_wire::host::{self, Begin, FromParty, News, Order, Ordered, Reach};
use baylee_party_wire::opening::Place;
use baylee_party_wire::room::{Ask, PartyView, Request, SentDeck, TableState, Tell};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use futures_util::{SinkExt as _, StreamExt as _};
use prost::Message as _;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, DuplexStream, duplex};
use tokio_tungstenite::tungstenite::Message as Frame;
use uuid::Uuid;

/// Longer than anything here takes on a machine full of other work.
const PATIENCE: Duration = Duration::from_secs(120);
/// Longer than every wait of a whole evening that goes well.
const EVENING: Duration = Duration::from_secs(300);

/// `work`, which ends: a connection that is only kept alive is no answer.
async fn soon<T>(what: &str, work: impl Future<Output = T>) -> T {
    let done = tokio::time::timeout(PATIENCE, work).await;
    done.unwrap_or_else(|_| panic!("{what} did not happen"))
}

/// The host's client at its two pipes.
struct Host {
    orders: DuplexStream,
    news: DuplexStream,
    records: Vec<u8>,
    last: u32,
}

impl Host {
    async fn send<T: serde::Serialize>(&mut self, message: &T) {
        let message = host::write(message).unwrap();
        self.orders.write_u32(message.len() as u32).await.unwrap();
        self.orders.write_all(&message).await.unwrap();
    }

    /// The next news; pieces of the record are put aside.
    async fn hear(&mut self) -> News {
        loop {
            let read = async {
                let mut message = vec![0; self.news.read_u32().await.unwrap() as usize];
                self.news.read_exact(&mut message).await.unwrap();
                FromParty::read(&message).unwrap()
            };
            match soon("news", read).await {
                FromParty::News(news) => return news,
                FromParty::Record { piece, .. } => self.records.extend(piece),
            }
        }
    }

    async fn order(&mut self, order: Order) {
        self.last += 1;
        let id = self.last;
        self.send(&Ordered { id, order }).await;
        loop {
            match self.hear().await {
                News::Door(_) | News::Came { .. } => {}
                news => return assert_eq!(news, News::Done { id }),
            }
        }
    }
}

/// Somebody at the party.
struct Guest {
    address: SocketAddr,
    inside: Inside,
    room: Connection,
    party: PartyView,
    last: u32,
}

impl Guest {
    async fn new(address: SocketAddr, inside: Inside) -> Self {
        let mut room = enter(address, &inside, Place::Room).await.unwrap();
        let Tell::Party(party) = tell(&mut room).await else {
            panic!("the first word is the party");
        };
        Self {
            address,
            inside,
            room,
            party: *party,
            last: 0,
        }
    }

    async fn ask(&mut self, ask: Ask) {
        self.last += 1;
        let id = self.last;
        let request = Request { id, ask };
        self.room.send(Frame::text(request.write())).await.unwrap();
        loop {
            match tell(&mut self.room).await {
                Tell::Party(party) => self.party = *party,
                other => return assert_eq!(other, Tell::Done { id }),
            }
        }
    }

    async fn see(&mut self, what: &str, is: impl Fn(&PartyView) -> bool) {
        soon(what, async {
            while !is(&self.party) {
                match tell(&mut self.room).await {
                    Tell::Party(party) => self.party = *party,
                    other => panic!("{what}: {other:?}"),
                }
            }
        })
        .await;
    }

    async fn sit(&mut self, table: Uuid, chair: u8) {
        self.ask(Ask::Sit { table, chair }).await;
        let deck = Box::new(SentDeck {
            name: "Forests".into(),
            format: String::new(),
            cards: vec!["60 Forest".into()],
            sideboard: Vec::new(),
            commanders: Vec::new(),
        });
        self.ask(Ask::Deck { table, deck }).await;
        self.ask(Ask::Ready { table, ready: true }).await;
    }

    async fn play(&self, table: Uuid) -> Seat {
        let place = Place::Seat(table);
        let mut seat = Seat(enter(self.address, &self.inside, place).await.unwrap());
        seat.send(Msg::SeatReady(v1::SeatReady {})).await;
        seat
    }
}

async fn tell(room: &mut Connection) -> Tell {
    soon("a word", async {
        loop {
            if let Frame::Text(text) = room.next().await.unwrap().unwrap() {
                return Tell::read(&text).unwrap();
            }
        }
    })
    .await
}

struct Seat(Connection);

impl Seat {
    async fn send(&mut self, msg: Msg) {
        let frame = Envelope { msg: Some(msg) }.encode_to_vec();
        self.0.send(Frame::binary(frame)).await.unwrap();
    }

    /// Reads until a frame is as wanted; `false` when the connection ended.
    async fn hear(&mut self, what: &str, wanted: impl Fn(&Msg) -> bool) -> bool {
        soon(what, async {
            loop {
                match self.0.next().await {
                    Some(Ok(Frame::Binary(frame))) => {
                        let msg = Envelope::decode(&frame[..]).unwrap().msg.unwrap();
                        if wanted(&msg) {
                            return true;
                        }
                    }
                    None | Some(Err(_) | Ok(Frame::Close(_))) => return false,
                    Some(Ok(_)) => {}
                }
            }
        })
        .await
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_and_a_guest_play_over_the_network_with_this_engine() {
    // Each wait below names itself. This one is for those that were forgotten.
    let evening = tokio::time::timeout(EVENING, Box::pin(a_host_and_a_guest_play()));
    evening.await.expect("an evening with an end");
}

async fn a_host_and_a_guest_play() {
    let engine = env!("CARGO_BIN_EXE_baylee-engine-local");
    let (orders, input) = duplex(1 << 20);
    let (output, news) = duplex(1 << 20);
    let party = tokio::spawn(baylee_party::run(
        input,
        output,
        baylee_party::Program::at(engine.into()),
    ));
    let mut host = Host {
        orders,
        news,
        records: Vec::new(),
        last: 0,
    };
    host.send(&Begin {
        versions: baylee_party::versions(),
        name: "Tuesday".into(),
        host: "Alva".into(),
        reach: Reach::Computer,
        port: 0,
    })
    .await;
    let News::Begun {
        party: id,
        port,
        key,
        person,
        pass,
    } = host.hear().await
    else {
        panic!("no party");
    };
    let code = loop {
        if let News::Door(door) = host.hear().await
            && let Some(code) = door.code
        {
            break JoinCode::typed(&code.0).unwrap();
        }
    };
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let inside = Inside {
        party: id,
        host: HostId::from_bytes(key),
        person,
        pass,
    };
    let mut alva = Guest::new(address, inside).await;
    let inside = prove(address, code, "Mira", &baylee_party::versions())
        .await
        .unwrap();
    let mut mira = Guest::new(address, inside).await;

    host.order(Order::OpenTable { chairs: 2 }).await;
    for guest in [&mut alva, &mut mira] {
        guest
            .see("the table", |party| party.tables.len() == 1)
            .await;
    }
    let table = mira.party.tables[0].id;
    alva.sit(table, 0).await;
    mira.sit(table, 1).await;
    host.order(Order::Start { table }).await;
    mira.see("the start", |party| {
        party.tables[0].state == TableState::Playing
    })
    .await;

    let mut first = alva.play(table).await;
    let mut second = mira.play(table).await;
    for seat in [&mut first, &mut second] {
        assert!(
            seat.hear("who plays", |msg| matches!(msg, Msg::GameStatic(_)))
                .await
        );
    }
    // Nobody may act before both have arrived; what comes earlier is not kept.
    let curtain = |msg: &Msg| matches!(msg, Msg::Curtain(_));
    for seat in [&mut first, &mut second] {
        assert!(seat.hear("the curtain", curtain).await);
    }
    second
        .send(Msg::PlayerAction(v1::PlayerActionMsg {
            game_id: String::new(),
            seat_token: String::new(),
            action: baylee_core::wire::encode(&PlayerAction::Concede),
        }))
        .await;
    // Both see how it ended, and then the table hangs up.
    for seat in [&mut first, &mut second] {
        assert!(
            seat.hear("the last view", |msg| matches!(msg, Msg::StateDelta(_)))
                .await
        );
        assert!(!seat.hear("the table hanging up", |_| false).await);
    }
    mira.see("the end", |party| party.tables[0].state == TableState::Over)
        .await;
    host.order(Order::CloseTable { table }).await;
    assert!(!host.records.is_empty(), "no record of the game");

    drop(host);
    soon("the end of the party", party).await.unwrap().unwrap();
}
