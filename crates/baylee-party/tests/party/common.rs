//! A whole party in one process: the real program over real sockets, a host's
//! client at its pipes, and an engine that plays along without a card.

use baylee_party::{Engines, Started};
use baylee_party_guest::{Connection, Inside};
use baylee_party_trust::{HostId, JoinCode};
use baylee_party_wire::host::{self, Begin, Door, FromParty, Heard, News, Order, Ordered, Reach};
use baylee_party_wire::opening::Place;
use baylee_party_wire::room::{Ask, PartyView, Refusal, Request, SentDeck, Tell};
use baylee_party_wire::table::{FromTable, MESSAGE_BYTES, Message, ToTable};
use futures_util::{SinkExt as _, StreamExt as _};
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, DuplexStream, duplex};
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message as Frame;
use uuid::Uuid;

/// Longer than anything here takes on a machine that is busy with other tests.
pub const PATIENCE: Duration = Duration::from_secs(60);

pub async fn soon<T>(what: &str, future: impl Future<Output = T>) -> T {
    let done = timeout(PATIENCE, future).await;
    done.unwrap_or_else(|_| panic!("{what} did not happen"))
}

async fn read(pipe: &mut DuplexStream) -> io::Result<Vec<u8>> {
    let mut message = vec![0; pipe.read_u32().await? as usize];
    pipe.read_exact(&mut message).await?;
    Ok(message)
}

async fn write(pipe: &mut DuplexStream, message: &[u8]) -> io::Result<()> {
    pipe.write_u32(u32::try_from(message.len()).unwrap())
        .await?;
    pipe.write_all(message).await
}

/// What an engine was told, one list a table.
pub type Told = Arc<Mutex<Vec<Vec<ToTable>>>>;

/// Engines that read every deck, deal every game, send every frame back to its
/// seat, and end the game on the frame `over`, or themselves on `break`.
#[derive(Default)]
pub struct Echo {
    pub told: Told,
}

impl Engines for Echo {
    fn start(&self) -> io::Result<Started> {
        let (input, mut heard) = duplex(1 << 20);
        let (mut said, output) = duplex(1 << 20);
        let told = self.told.clone();
        let table = {
            let mut told = told.lock().unwrap();
            told.push(Vec::new());
            told.len() - 1
        };
        tokio::spawn(async move {
            while let Ok(message) = read(&mut heard).await {
                let replies = match Message::<ToTable>::read(message).unwrap() {
                    Message::Said(said) => {
                        let reply = match said.clone() {
                            ToTable::Hello(engine) => {
                                vec![Message::Said(FromTable::Hello(engine)), Message::Work(2)]
                            }
                            ToTable::Read { deck, .. } => {
                                vec![Message::Said(FromTable::Read { deck, cards: 60 })]
                            }
                            ToTable::Judge { round, chairs, .. } => {
                                vec![Message::Said(FromTable::Judged {
                                    round,
                                    warnings: vec![None; chairs.len()],
                                })]
                            }
                            ToTable::Start(_) => vec![Message::Said(FromTable::Dealt)],
                            _ => Vec::new(),
                        };
                        told.lock().unwrap()[table].push(said);
                        reply
                    }
                    Message::Frame { seat, frame } => match &*frame {
                        b"over" => vec![
                            Message::Frame {
                                seat,
                                frame: b"won".to_vec(),
                            },
                            Message::Record(b"the end".to_vec()),
                            Message::Said(FromTable::Over),
                        ],
                        b"break" => return,
                        // As much as a table may say at once, many times.
                        b"flood" => (0..8)
                            .map(|_| Message::Frame {
                                seat,
                                frame: vec![0; MESSAGE_BYTES - 2],
                            })
                            .collect(),
                        _ => vec![Message::Frame { seat, frame }],
                    },
                    _ => panic!("no such message to a table"),
                };
                for reply in replies {
                    if write(&mut said, &reply.write().unwrap()).await.is_err() {
                        return;
                    }
                }
            }
        });
        Ok(Started {
            input: Box::new(input),
            output: Box::new(output),
            child: None,
        })
    }
}

/// The host's client: the pipes, and what came over them.
pub struct Host {
    orders: DuplexStream,
    news: DuplexStream,
    pub ran: JoinHandle<Result<(), baylee_party::Stopped>>,
    pub address: SocketAddr,
    pub inside: Inside,
    pub door: Door,
    pub records: Vec<(Uuid, Vec<u8>)>,
    /// Who came in, and from where.
    pub came: Vec<(u32, IpAddr)>,
    pub told: Told,
    last: u32,
}

pub fn begin() -> Begin {
    Begin {
        versions: baylee_party::versions(),
        name: "Tuesday".into(),
        host: "Alva".into(),
        reach: Reach::Computer,
        port: 0,
    }
}

/// Starts the program with this beginning. Its pipes, and where it ends.
pub async fn program(
    begin: &Begin,
) -> (
    DuplexStream,
    DuplexStream,
    JoinHandle<Result<(), baylee_party::Stopped>>,
    Told,
) {
    let (mut orders, input) = duplex(1 << 20);
    let (output, news) = duplex(1 << 20);
    let engines = Echo::default();
    let told = engines.told.clone();
    let ran = tokio::spawn(baylee_party::run(input, output, engines));
    write(&mut orders, &host::write(begin).unwrap())
        .await
        .unwrap();
    (orders, news, ran, told)
}

pub async fn next_news(news: &mut DuplexStream) -> Option<FromParty> {
    let message = soon("news", read(news)).await.ok()?;
    Some(FromParty::read(&message).unwrap())
}

impl Host {
    /// A party with its code on the screen.
    pub async fn new() -> Self {
        Self::with(begin()).await
    }

    pub async fn with(begin: Begin) -> Self {
        let (orders, mut news, ran, told) = program(&begin).await;
        let Some(FromParty::News(News::Begun {
            party,
            port,
            key,
            person,
            pass,
        })) = next_news(&mut news).await
        else {
            panic!("no party");
        };
        let mut host = Self {
            orders,
            news,
            ran,
            address: SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            inside: Inside {
                party,
                host: HostId::from_bytes(key),
                person,
                pass,
            },
            door: Door {
                code: None,
                locked: false,
                guessed: false,
                crowded: false,
                heard: Heard::Nowhere,
                networks: Vec::new(),
            },
            records: Vec::new(),
            came: Vec::new(),
            told,
            last: 0,
        };
        host.wait_for(|door| door.code.is_some()).await;
        host
    }

    /// Hears one thing. What came of an order, if it is that.
    async fn hear(&mut self) -> Option<(u32, Result<(), Refusal>)> {
        match next_news(&mut self.news).await.expect("the party ended") {
            FromParty::News(News::Door(door)) => self.door = door,
            FromParty::News(News::Came { person, address }) => self.came.push((person, address)),
            FromParty::News(News::Done { id }) => return Some((id, Ok(()))),
            FromParty::News(News::Refused { id, why }) => return Some((id, Err(why))),
            FromParty::News(other) => panic!("{other:?}"),
            FromParty::Record { table, piece } => self.records.push((table, piece)),
        }
        None
    }

    pub async fn wait_for(&mut self, door: impl Fn(&Door) -> bool) {
        while !door(&self.door) {
            self.hear().await;
        }
    }

    pub async fn wait_for_a_record(&mut self) -> (Uuid, Vec<u8>) {
        while self.records.is_empty() {
            self.hear().await;
        }
        self.records.remove(0)
    }

    pub async fn order(&mut self, order: Order) -> Result<(), Refusal> {
        self.last += 1;
        let id = self.last;
        let message = host::write(&Ordered { id, order }).unwrap();
        write(&mut self.orders, &message).await.unwrap();
        loop {
            if let Some((answered, what)) = self.hear().await {
                assert_eq!(answered, id);
                return what;
            }
        }
    }

    pub fn code(&self) -> JoinCode {
        let code = self.door.code.as_ref().expect("a code");
        JoinCode::typed(&code.0).expect("six digits")
    }

    /// A code that is not this one.
    pub fn wrong_code(&self) -> JoinCode {
        let code = &self.door.code.as_ref().expect("a code").0;
        let first = if code.starts_with('1') { '2' } else { '1' };
        let digits: String = code.chars().filter(char::is_ascii_digit).skip(1).collect();
        JoinCode::typed(&format!("{first}{digits}")).expect("six digits")
    }

    /// Somebody with the code.
    pub async fn guest(&self, name: &str) -> Guest {
        let inside =
            baylee_party_guest::prove(self.address, self.code(), name, &baylee_party::versions())
                .await
                .expect("the code fits");
        Guest::enter(self.address, inside).await
    }

    /// The host in their own room.
    pub async fn themselves(&self) -> Guest {
        Guest::enter(self.address, self.inside.clone()).await
    }

    /// Hangs up as a client that crashed.
    pub async fn vanish(self) -> Result<(), baylee_party::Stopped> {
        drop((self.orders, self.news));
        soon("the end", self.ran).await.unwrap()
    }
}

/// Somebody in the room.
pub struct Guest {
    pub address: SocketAddr,
    pub inside: Inside,
    pub room: Connection,
    pub party: PartyView,
    last: u32,
}

impl Guest {
    pub async fn enter(address: SocketAddr, inside: Inside) -> Self {
        let mut room = baylee_party_guest::enter(address, &inside, Place::Room)
            .await
            .expect("the pass fits");
        let Some(Tell::Party(party)) = next_tell(&mut room).await else {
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

    pub async fn ask(&mut self, ask: Ask) -> Result<(), Refusal> {
        self.last += 1;
        let id = self.last;
        let request = Request { id, ask };
        self.room.send(Frame::text(request.write())).await.unwrap();
        loop {
            match next_tell(&mut self.room).await.expect("an answer") {
                Tell::Party(party) => self.party = *party,
                Tell::Done { id: done } => {
                    assert_eq!(done, id);
                    return Ok(());
                }
                Tell::Refused { id: refused, why } => {
                    assert_eq!(refused, id);
                    return Err(why);
                }
                Tell::Bye(bye) => panic!("{bye:?}"),
            }
        }
    }

    /// Reads until the party is as described.
    pub async fn see(&mut self, what: &str, is: impl Fn(&PartyView) -> bool) {
        while !is(&self.party) {
            let tell = soon(what, next_tell(&mut self.room)).await;
            match tell.unwrap_or_else(|| panic!("{what}: the connection ended")) {
                Tell::Party(party) => self.party = *party,
                other => panic!("{what}: {other:?}"),
            }
        }
    }

    pub async fn sit_with_a_deck(&mut self, table: Uuid, chair: u8) {
        self.ask(Ask::Sit { table, chair }).await.unwrap();
        let deck = Box::new(deck());
        self.ask(Ask::Deck { table, deck }).await.unwrap();
        self.ask(Ask::Ready { table, ready: true }).await.unwrap();
    }

    pub async fn seat(&self, table: Uuid) -> Result<Connection, baylee_party_guest::Outside> {
        baylee_party_guest::enter(self.address, &self.inside, Place::Seat(table)).await
    }
}

pub fn deck() -> SentDeck {
    SentDeck {
        name: "Green".into(),
        format: String::new(),
        cards: vec!["60 Forest".into()],
        sideboard: Vec::new(),
        commanders: Vec::new(),
    }
}

/// The next thing the host says; `None` when the connection has ended.
pub async fn next_tell(room: &mut Connection) -> Option<Tell> {
    loop {
        match soon("a word", room.next()).await? {
            Ok(Frame::Text(text)) => return Some(Tell::read(&text).unwrap()),
            Ok(Frame::Close(_)) | Err(_) => return None,
            Ok(_) => {}
        }
    }
}

/// The next frame of a seat; `None` when the connection has ended.
pub async fn next_frame(seat: &mut Connection) -> Option<Vec<u8>> {
    loop {
        match soon("a frame", seat.next()).await? {
            Ok(Frame::Binary(frame)) => return Some(frame.into()),
            Ok(Frame::Close(_)) | Err(_) => return None,
            Ok(_) => {}
        }
    }
}
