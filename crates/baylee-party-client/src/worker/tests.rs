//! Whole evenings: a host's page and guests' pages against the real party, whose
//! engines only send every frame back.

mod wall;

use crate::page::{NoAnswer, NotIn, Over, Page, Standing, Way};
use crate::{Code, Hosted, Lan, LanTable, Press, SeatEvent, SeatLine};
use baylee_party::{Engines, Started};
use baylee_party_firewall::Firewall;
use baylee_party_wire::host::{Heard, Order};
use baylee_party_wire::room::{Ask, DeckState, Refusal, SentDeck, TableState};
use baylee_party_wire::table::{FromTable, Message, ToTable};
use std::io;
use std::net::SocketAddr;
use std::ops::ControlFlow;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, DuplexStream, duplex};
use tokio::task::JoinHandle;
use uuid::Uuid;

/// Longer than anything here takes on a machine that is busy with other tests.
const PATIENCE: Duration = Duration::from_secs(60);

struct Echo;

impl Engines for Echo {
    fn start(&self) -> io::Result<Started> {
        let (input, heard) = duplex(1 << 20);
        let (said, output) = duplex(1 << 20);
        tokio::spawn(echo(heard, said));
        Ok(Started {
            input: Box::new(input),
            output: Box::new(output),
            child: None,
        })
    }
}

async fn echo(mut heard: DuplexStream, mut said: DuplexStream) {
    while let Ok(length) = heard.read_u32().await {
        let mut message = vec![0; length as usize];
        heard.read_exact(&mut message).await.unwrap();
        let replies = match Message::<ToTable>::read(message).unwrap() {
            Message::Said(ToTable::Hello(engine)) => {
                vec![Message::Said(FromTable::Hello(engine)), Message::Work(2)]
            }
            Message::Said(ToTable::Read { deck, .. }) => {
                vec![Message::Said(FromTable::Read { deck, cards: 60 })]
            }
            Message::Said(ToTable::Judge { round, chairs, .. }) => {
                let warnings = vec![None; chairs.len()];
                vec![Message::Said(FromTable::Judged { round, warnings })]
            }
            Message::Said(ToTable::Start(_)) => vec![Message::Said(FromTable::Dealt)],
            Message::Frame { frame, .. } if frame == b"over" => vec![
                Message::Record(b"the end".to_vec()),
                Message::Said(FromTable::Over),
            ],
            Message::Frame { seat, frame } => vec![Message::Frame { seat, frame }],
            _ => Vec::new(),
        };
        for reply in replies {
            let reply = reply.write().unwrap();
            if said.write_u32(reply.len() as u32).await.is_err() {
                return;
            }
            let _ = said.write_all(&reply).await;
        }
    }
}

type Kept = Arc<Mutex<Vec<(Uuid, Vec<u8>)>>>;

struct Evening {
    host: Lan,
    told: mpsc::Receiver<SocketAddr>,
    /// Where it is, once it is open.
    address: SocketAddr,
    records: Kept,
    program: JoinHandle<Result<(), baylee_party::Stopped>>,
    /// Between the page and the program. Without them neither has the other.
    pipes: JoinHandle<()>,
}

/// A party on this computer, with its host's page. It is open and shows its code.
async fn evening() -> Evening {
    let mut evening = behind(None);
    evening.opens().await;
    evening
}

/// A party that opens when this firewall lets it.
fn behind(firewall: Option<Firewall>) -> Evening {
    let (orders, mut ordered) = duplex(1 << 20);
    let (mut input, heard) = duplex(1 << 20);
    let (output, mut told_us) = duplex(1 << 20);
    let (mut told_page, news) = duplex(1 << 20);
    let program = tokio::spawn(baylee_party::run(heard, output, Echo));
    let pipes = tokio::spawn(async move {
        let _ = tokio::join!(
            async {
                let _ = tokio::io::copy(&mut ordered, &mut input).await;
                drop(input);
            },
            async {
                let _ = tokio::io::copy(&mut told_us, &mut told_page).await;
                drop(told_page);
            },
        );
    });
    let records = Kept::default();
    let kept = records.clone();
    let party = Hosted {
        party: "Tuesday".into(),
        host: "Alva".into(),
        records: Box::new(move |table, piece| kept.lock().unwrap().push((table, piece.to_vec()))),
    };
    let (sent, told) = mpsc::channel();
    let line = super::rehearse_behind(party, orders, news, sent, firewall);
    Evening {
        host: Lan::new(line),
        told,
        address: SocketAddr::from(([0, 0, 0, 0], 0)),
        records,
        program,
        pipes,
    }
}

/// Polls like a screen does until the page is so.
async fn until(lan: &mut Lan, what: &str, so: impl Fn(&Page) -> bool) {
    let wait = async {
        while !so(lan.page()) {
            tokio::time::sleep(Duration::from_millis(5)).await;
            lan.poll();
        }
    };
    let came = tokio::time::timeout(PATIENCE, wait).await.is_ok();
    assert!(came, "{what} did not come: {:?}", lan.page());
}

fn code(page: &Page) -> Option<String> {
    match &inside(page)?.door.as_ref()?.way {
        Way::Open(code) => Some(code.0.clone()),
        _ => None,
    }
}

fn inside(page: &Page) -> Option<&crate::Inside> {
    match page {
        Page::Inside(inside) => Some(inside),
        _ => None,
    }
}

fn refused(page: &Page) -> Option<NotIn> {
    match page {
        Page::Answered(answered) if !answered.checking => answered.refused,
        _ => None,
    }
}

fn come_in(name: &str, code: &str) -> Press {
    Press::ComeIn {
        name: name.into(),
        code: Code(code.into()),
    }
}

impl Evening {
    /// Until its host sees the code.
    async fn opens(&mut self) {
        until(&mut self.host, "the code", |page| code(page).is_some()).await;
        self.address = self.told.try_recv().unwrap();
    }

    /// The program stops by itself, and without a complaint.
    async fn ends(self) {
        drop(self.host);
        let ended = tokio::time::timeout(PATIENCE, self.program).await;
        ended.expect("a program that ends").unwrap().unwrap();
    }

    async fn guest(&mut self, name: &str) -> Lan {
        let mut guest = Lan::knock(self.address.to_string());
        until(&mut guest, "an answer", |page| {
            matches!(page, Page::Answered(_))
        })
        .await;
        self.host.poll();
        guest.press(come_in(name, &code(self.host.page()).unwrap()));
        until(&mut guest, "the room", |page| inside(page).is_some()).await;
        guest
    }
}

/// The table's side of a seat.
struct Seat {
    line: SeatLine,
    events: mpsc::Receiver<SeatEvent>,
}

fn connect(table: &LanTable) -> Seat {
    let (heard, events) = mpsc::channel();
    let line = table.connect(Box::new(move |event| match heard.send(event) {
        Ok(()) => ControlFlow::Continue(()),
        Err(_) => ControlFlow::Break(()),
    }));
    Seat { line, events }
}

impl Seat {
    async fn next(&self) -> SeatEvent {
        for _ in 0..PATIENCE.as_millis() / 5 {
            if let Ok(event) = self.events.try_recv() {
                return event;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("nothing came to the seat")
    }
}

fn deck() -> SentDeck {
    SentDeck {
        name: "Green".into(),
        format: String::new(),
        cards: vec!["60 Forest".into()],
        sideboard: Vec::new(),
        commanders: Vec::new(),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn two_pages_play_a_game_and_the_host_ends_the_evening() {
    let mut evening = evening().await;
    let mut mira = evening.guest("Mira").await;
    assert!(!inside(mira.page()).unwrap().hosting());
    // A guest's page gives no orders.
    mira.press(Press::Order(Order::End));
    evening
        .host
        .press(Press::Order(Order::OpenTable { chairs: 2 }));
    for (lan, chair) in [(&mut evening.host, 0), (&mut mira, 1)] {
        until(lan, "a table", |page| {
            !inside(page).unwrap().party.tables.is_empty()
        })
        .await;
        let table = inside(lan.page()).unwrap().party.tables[0].id;
        lan.press(Press::Ask(Ask::Sit { table, chair }));
        lan.press(Press::Ask(Ask::Deck {
            table,
            deck: Box::new(deck()),
        }));
        let seat = usize::from(chair);
        until(lan, "the deck", |page| {
            let table = &inside(page).unwrap().party.tables[0];
            matches!(table.chairs[seat].deck, DeckState::Chosen { .. })
        })
        .await;
        lan.press(Press::Ask(Ask::Ready { table, ready: true }));
    }
    let startable = |page: &Page| {
        let inside = inside(page).unwrap();
        inside.party.tables[0].startable && !inside.waiting
    };
    until(&mut evening.host, "a table to start", startable).await;
    let table = inside(evening.host.page()).unwrap().party.tables[0].id;
    assert!(evening.host.take_table().is_none());
    evening.host.press(Press::Order(Order::Start { table }));

    let mut seats = Vec::new();
    for (lan, chair) in [(&mut evening.host, 0), (&mut mira, 1)] {
        until(lan, "the game", |page| {
            inside(page).unwrap().playing == Some(table)
        })
        .await;
        let seat = lan.take_table().unwrap();
        assert_eq!((seat.table, seat.seat), (table, chair));
        assert!(lan.take_table().is_none());
        let line = connect(&seat);
        assert!(matches!(line.next().await, SeatEvent::Opened));
        assert!(line.line.send(b"hello".to_vec()));
        assert!(matches!(line.next().await, SeatEvent::Frame(frame) if frame == b"hello"));
        seats.push((seat, line));
    }
    // The table calls again after its connection was lost, and gets the same seat.
    let (seat, line) = seats.pop().unwrap();
    let Seat { line, events } = line;
    drop(line);
    assert!(matches!(
        events.recv_timeout(PATIENCE).unwrap(),
        SeatEvent::Closed
    ));
    let line = connect(&seat);
    assert!(matches!(line.next().await, SeatEvent::Opened));
    assert!(line.line.send(b"over".to_vec()));
    for lan in [&mut evening.host, &mut mira] {
        until(lan, "the end of the game", |page| {
            let inside = inside(page).unwrap();
            inside.playing.is_none() && inside.party.tables[0].state == TableState::Over
        })
        .await;
    }
    assert_eq!(
        *evening.records.lock().unwrap(),
        [(table, b"the end".to_vec())]
    );
    assert!(matches!(connect(&seat).next().await, SeatEvent::Gone));

    evening.host.press(Press::Order(Order::End));
    for lan in [&mut evening.host, &mut mira] {
        until(lan, "the end", |page| *page == Page::Over(Over::Ended)).await;
    }
    // Out of the party there is nobody left to call, and the table hears that too.
    assert!(matches!(connect(&seat).next().await, SeatEvent::Gone));
    evening.ends().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_reads_what_was_wrong_and_comes_in_after_it() {
    let mut evening = evening().await;
    let right = code(evening.host.page()).unwrap();
    let mut mira = Lan::knock(evening.address.to_string());
    until(&mut mira, "an answer", |page| {
        matches!(page, Page::Answered(answered) if answered.standing == Standing::Open
            && answered.party == "Tuesday" && answered.host == "Alva")
    })
    .await;
    let wrong = if right == "111111" {
        "222222"
    } else {
        "111111"
    };
    for (name, code, why) in [
        ("Mira", "12", NotIn::Digits),
        ("M", right.as_str(), NotIn::Name),
        ("Mira", wrong, NotIn::Code),
    ] {
        mira.press(come_in(name, code));
        until(&mut mira, "a refusal", |page| refused(page) == Some(why)).await;
    }
    // The host locks the party, and she looks again.
    evening.host.press(Press::Order(Order::Lock));
    until(&mut evening.host, "the lock", |page| {
        inside(page).unwrap().door.as_ref().unwrap().way == Way::Locked
    })
    .await;
    mira.press(Press::Again);
    until(
        &mut mira,
        "a locked door",
        |page| matches!(page, Page::Answered(answered) if answered.standing == Standing::Locked),
    )
    .await;
    evening.host.press(Press::Order(Order::Unlock));
    until(&mut evening.host, "a new code", |page| {
        code(page).is_some_and(|new| new != right)
    })
    .await;
    mira.press(Press::Again);
    until(
        &mut mira,
        "an open door",
        |page| matches!(page, Page::Answered(answered) if answered.standing == Standing::Open),
    )
    .await;
    mira.press(come_in("Mira", &code(evening.host.page()).unwrap()));
    until(&mut mira, "the room", |page| inside(page).is_some()).await;

    // What the room refuses is on the page until the next press.
    let nowhere = Ask::Stand {
        table: Uuid::from_u128(7),
    };
    mira.press(Press::Ask(nowhere));
    until(&mut mira, "a refusal", |page| {
        inside(page).unwrap().refused == Some(Refusal::NoTable)
    })
    .await;
    // And the host sends her away.
    let you = inside(mira.page()).unwrap().party.you;
    evening
        .host
        .press(Press::Order(Order::Remove { person: you }));
    until(&mut mira, "the word", |page| {
        *page == Page::Over(Over::Removed)
    })
    .await;
    // The host closes the page: the party ends with it.
    evening.ends().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_host_says_whether_a_newcomer_was_here_before() {
    let mut evening = evening().await;
    let away = |page: &Page| {
        let people = &inside(page).unwrap().party.people;
        people.iter().any(|one| one.name == "Mira" && !one.here)
    };
    for yes in [false, true] {
        let first = evening.guest("Mira").await;
        drop(first);
        until(&mut evening.host, "her leaving", away).await;
        let mut again = evening.guest("Mira").await;
        let person = inside(again.page()).unwrap().party.you;
        let asked = |page: &Page| {
            let same = inside(page)?.same.clone()?;
            (same.person == person && same.address.is_loopback()).then_some(same)
        };
        let host = &mut evening.host;
        until(host, "the question", |page| asked(page).is_some()).await;
        let was = asked(host.page()).unwrap().was;
        // The answer to a question about somebody else is none to this one.
        for (person, was) in [(person + 1, was), (person, was + 9)] {
            let yes = true;
            host.press(Press::Same { person, was, yes });
        }
        host.press(Press::Same { person, was, yes });
        until(host, "no more of it", |page| {
            asked(page).is_none_or(|same| same.was != was) && !inside(page).unwrap().waiting
        })
        .await;
        assert_eq!(inside(host.page()).unwrap().refused, None);
        let named = |page: &Page| {
            let inside = inside(page).unwrap();
            let me = inside.party.person(inside.party.you).unwrap();
            me.name == "Mira"
        };
        if yes {
            until(&mut again, "her name", named).await;
        } else {
            assert!(!named(again.page()));
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_without_a_program_reads_so_and_their_guests_that_it_ended() {
    let mut evening = evening().await;
    let mut mira = evening.guest("Mira").await;
    let door = inside(evening.host.page()).unwrap().door.clone().unwrap();
    assert_eq!((door.heard, door.address()), (Heard::Nowhere, None));
    evening.pipes.abort();
    for (lan, over) in [(&mut evening.host, Over::Program), (&mut mira, Over::Ended)] {
        until(lan, "the end", |page| *page == Page::Over(over)).await;
    }
}

/// The network of a guest: connections go through until it is cut.
struct Cable {
    address: SocketAddr,
    to: SocketAddr,
    works: JoinHandle<()>,
}

impl Cable {
    fn plug(at: &str, to: SocketAddr) -> Self {
        let socket = tokio::net::TcpSocket::new_v4().unwrap();
        socket.set_reuseaddr(true).unwrap();
        socket.bind(at.parse().unwrap()).unwrap();
        let listener = socket.listen(16).unwrap();
        let address = listener.local_addr().unwrap();
        let works = tokio::spawn(async move {
            let mut through = tokio::task::JoinSet::new();
            while let Ok((mut near, _)) = listener.accept().await {
                through.spawn(async move {
                    let mut far = tokio::net::TcpStream::connect(to).await.unwrap();
                    let _ = tokio::io::copy_bidirectional(&mut near, &mut far).await;
                });
            }
        });
        Self { address, to, works }
    }

    async fn cut(self) -> (String, SocketAddr) {
        self.works.abort();
        let _ = self.works.await;
        (self.address.to_string(), self.to)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_calls_the_host_until_the_network_is_back() {
    let mut evening = evening().await;
    let cable = Cable::plug("127.0.0.1:0", evening.address);
    evening.address = cable.address;
    let mut mira = evening.guest("Mira").await;
    let you = inside(mira.page()).unwrap().party.you;
    let (at, to) = cable.cut().await;
    until(&mut mira, "calling", |page| inside(page).unwrap().calling).await;
    let here = |page: &Page| inside(page).unwrap().party.person(you).map(|her| her.here);
    until(&mut evening.host, "her absence", |page| {
        here(page) == Some(false)
    })
    .await;
    let _again = Cable::plug(&at, to);
    until(&mut mira, "the host", |page| !inside(page).unwrap().calling).await;
    assert_eq!(inside(mira.page()).unwrap().party.you, you);
    until(&mut evening.host, "her", |page| here(page) == Some(true)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn where_no_party_is_the_page_says_so() {
    let mut lan = Lan::knock("the kitchen".into());
    until(&mut lan, "the word", |page| {
        *page == Page::NoAnswer(NoAnswer::Address)
    })
    .await;
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = closed.local_addr().unwrap();
    drop(closed);
    let mut lan = Lan::knock(address.to_string());
    until(&mut lan, "the word", |page| {
        *page == Page::NoAnswer(NoAnswer::Nobody)
    })
    .await;
    // Somebody who is no party, and hangs up.
    let other = std::net::TcpListener::bind(address).unwrap();
    std::thread::spawn(move || drop(other.accept()));
    lan.press(Press::Again);
    until(&mut lan, "the word", |page| {
        *page == Page::NoAnswer(NoAnswer::NoParty)
    })
    .await;
}
