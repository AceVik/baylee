//! A party in one process with everything real but the screens: two pages, the party's
//! program, the engine it starts, and the hosts the tables get.

use super::{by_game, ends, host};
use crate::InstalledHost;
use crate::host::record::Record;
use crate::host::{HostMessage, LinkState};
use crate::records::LiveRecord;
use baylee_client_core::Phrase;
use baylee_client_core::bugreport::{gzip, inflate};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_party::{Engines, Started};
use baylee_party_client::{Code, Hosted, Inside, Lan, Page, Press, Way};
use baylee_party_wire::host::Order;
use baylee_party_wire::room::{Ask, DeckState, SentDeck};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, DuplexStream, duplex};
use tokio::runtime::Handle;
use uuid::Uuid;

/// Longer than anything here takes on a machine full of other work.
const PATIENCE: Duration = Duration::from_secs(120);

/// This engine on a thread instead of in a process.
struct Threads;

struct Blocking(DuplexStream, Handle);

impl Read for Blocking {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.1.block_on(self.0.read(buffer))
    }
}

impl Write for Blocking {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.1.block_on(self.0.write(bytes))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.1.block_on(self.0.flush())
    }
}

impl Engines for Threads {
    fn start(&self) -> io::Result<Started> {
        let (input, heard) = duplex(1 << 20);
        let (said, output) = duplex(1 << 20);
        let (heard, said) = (
            Blocking(heard, Handle::current()),
            Blocking(said, Handle::current()),
        );
        std::thread::spawn(move || {
            let foresight = baylee_gamehost::HostForesight::default();
            let _ = baylee_engine_table::run(heard, said, foresight, || {});
        });
        Ok(Started {
            input: Box::new(input),
            output: Box::new(output),
            child: None,
        })
    }
}

fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let since = Instant::now();
    while !done() {
        assert!(since.elapsed() < PATIENCE, "{what} did not happen");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn inside(lan: &Lan) -> Option<&Inside> {
    match lan.page() {
        Page::Inside(inside) => Some(inside),
        _ => None,
    }
}

fn until(lan: &mut Lan, what: &str, so: impl Fn(&Inside) -> bool) {
    let since = Instant::now();
    while !inside(lan).is_some_and(&so) {
        assert!(since.elapsed() < PATIENCE, "{what}: {:?}", lan.page());
        std::thread::sleep(Duration::from_millis(5));
        lan.poll();
    }
}

/// Takes the chair with a deck and gets ready.
fn sit(lan: &mut Lan, chair: u8) {
    until(lan, "a table", |inside| !inside.party.tables.is_empty());
    let table = inside(lan).unwrap().party.tables[0].id;
    let deck = Box::new(SentDeck {
        name: "Forests".into(),
        format: String::new(),
        cards: vec!["60 Forest".into()],
        sideboard: Vec::new(),
        commanders: Vec::new(),
    });
    lan.press(Press::Ask(Ask::Sit { table, chair }));
    lan.press(Press::Ask(Ask::Deck { table, deck }));
    // The engine reads the deck first. Nobody is ready with one it has not read.
    until(lan, "the deck", |inside| {
        let chair = &inside.party.tables[0].chairs[usize::from(chair)];
        matches!(chair.deck, DeckState::Chosen { .. })
    });
    lan.press(Press::Ask(Ask::Ready { table, ready: true }));
}

/// A client at the table, whose screen needs no time to load.
struct Player {
    host: InstalledHost,
    own: Option<u8>,
    views: usize,
    /// Whether the curtain is up. Before that the engine takes no move.
    plays: bool,
    /// Whether the table has said how the game ended.
    over: bool,
}

impl Player {
    fn new(lan: &mut Lan) -> Self {
        until(lan, "the game", |inside| inside.playing.is_some());
        Self {
            host: host(lan.take_table().expect("a table")),
            own: None,
            views: 0,
            plays: false,
            over: false,
        }
    }

    fn look(&mut self) {
        for message in self.host.0.poll() {
            match message {
                HostMessage::Static(game) => {
                    self.own = Some(game.your_seat.get());
                    // Said again after a cut while loading, as the renderer does: the
                    // table may not have heard it.
                    if !self.plays {
                        self.host.0.ready();
                    }
                }
                HostMessage::Curtain => self.plays = true,
                HostMessage::Choice(asked, _) => {
                    self.over |= matches!(*asked, Pending::GameOver(_));
                }
                HostMessage::View(view, _) => {
                    assert_eq!(Some(view.seat.get()), self.own);
                    self.views += 1;
                }
                HostMessage::Failed(why) => panic!("{why}"),
                _ => {}
            }
        }
    }

    /// Loses the network for a moment, and is back.
    fn is_cut_off(&mut self) {
        self.host.0.suspend();
        assert_eq!(self.host.0.link(), LinkState::Down);
        self.host.0.reconnect().unwrap();
        assert_eq!(self.host.0.link(), LinkState::Connecting);
        self.sees("the board again");
    }

    fn sees(&mut self, what: &str) {
        let before = self.views;
        wait(what, || {
            self.look();
            self.views > before && self.host.0.link() == LinkState::Up
        });
    }
}

#[test]
fn two_tables_play_at_a_party_and_one_comes_back_after_each_cut() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let entered = runtime.enter();
    let folder = std::env::temp_dir().join(format!("baylee-lan-{}", Uuid::now_v7()));
    let (orders, input) = duplex(1 << 20);
    let (output, news) = duplex(1 << 20);
    let program = runtime.spawn(baylee_party::run(input, output, Threads));
    let party = Hosted {
        party: "Tuesday".into(),
        host: "Alva".into(),
        records: kept_in(folder.clone()),
    };
    let (mut alva, address) = Lan::rehearsal(party, orders, news);
    let address = address.recv_timeout(PATIENCE).expect("an open party");
    until(&mut alva, "the code", |inside| {
        matches!(&inside.door.as_ref().unwrap().way, Way::Open(_))
    });
    let Way::Open(code) = inside(&alva).unwrap().door.clone().unwrap().way else {
        unreachable!("it was open");
    };
    let mut mira = Lan::knock(address.to_string());
    wait("an answer", || {
        mira.poll();
        matches!(mira.page(), Page::Answered(_))
    });
    mira.press(Press::ComeIn {
        name: "Mira".into(),
        code: Code(code.0.clone()),
    });
    until(&mut mira, "the room", |_| true);
    alva.press(Press::Order(Order::OpenTable { chairs: 2 }));
    sit(&mut alva, 0);
    sit(&mut mira, 1);
    until(&mut alva, "two who are ready", |inside| {
        inside.party.tables[0].startable
    });
    let table = inside(&alva).unwrap().party.tables[0].id;
    alva.press(Press::Order(Order::Start { table }));

    let mut players = [Player::new(&mut alva), Player::new(&mut mira)];
    // Once before the game has begun: the table waits for them.
    players[1].sees("the board");
    assert!(!players[1].plays);
    players[1].is_cut_off();
    wait("both curtains", || {
        players.iter_mut().for_each(Player::look);
        players.iter().all(|player| player.plays)
    });
    assert_eq!(
        players.each_ref().map(|player| player.own),
        [Some(0), Some(1)]
    );
    let [first, second] = &mut players;
    assert_eq!(second.host.0.seat().get(), 1);
    assert_eq!(second.host.0.seat_token(), None);

    // And once in the middle of it.
    second.is_cut_off();

    // They give up, and the game is over for both.
    second.host.0.submit(PlayerAction::Concede);
    // The table hangs up right behind its last word. Both can come in one look,
    // so nobody waits for the end on a line that is up.
    wait("the end", || {
        first.look();
        first.over
    });
    until(&mut alva, "the end in the room", |inside| {
        inside.playing.is_none()
    });
    wait("one record with an end", || {
        let files: Vec<_> = std::fs::read_dir(&folder).unwrap().flatten().collect();
        let [file] = files.as_slice() else {
            return false;
        };
        let record = std::fs::read(file.path()).ok().and_then(|it| inflate(&it));
        record.is_some_and(|record| ends(&record))
    });

    // Out of the party the seat is gone, and nothing calls for it again.
    drop(mira);
    second.host.0.suspend();
    second.host.0.reconnect().unwrap();
    wait("the word that it is gone", || {
        second.look();
        second.host.0.link() == LinkState::Closed(Phrase::LinkGaveUp)
    });
    drop(alva);
    let ended = runtime.block_on(async { tokio::time::timeout(PATIENCE, program).await });
    ended.expect("a program that ends").unwrap().unwrap();
    drop(entered);
    std::fs::remove_dir_all(folder).unwrap();
}

fn kept_in(folder: PathBuf) -> baylee_party_client::Records {
    by_game(move |name| {
        let writer = LiveRecord::in_folder(Some(folder.clone()), name);
        Some(Record::with_writer(writer, None))
    })
}

#[test]
fn every_game_has_its_file_and_a_finished_one_takes_nothing_more() {
    let folder = std::env::temp_dir().join(format!("baylee-lan-{}", Uuid::now_v7()));
    let mut keep = kept_in(folder.clone());
    let games = [1, 2].map(Uuid::from_u128);
    for piece in ["{\"kind\":\"header\"}\n", "{\"kind\":\"input\"}\n"] {
        for game in games {
            keep(game, &gzip(piece.as_bytes()));
        }
    }
    keep(
        games[0],
        &gzip(b"{\"kind\":\"input\"}\n{\"kind\":\"end\"}\n"),
    );
    keep(games[0], &gzip(b"{\"kind\":\"input\"}\n"));
    drop(keep);
    let mut lengths: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|file| inflate(&std::fs::read(file.unwrap().path()).unwrap()).unwrap())
        .map(|record| record.split_inclusive(|byte| *byte == b'\n').count())
        .collect();
    lengths.sort_unstable();
    assert_eq!(lengths, [2, 4]);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn only_a_whole_last_line_ends_a_record() {
    assert!(ends(b"{\"kind\":\"end\",\"n\":1}\n"));
    assert!(ends(b"{\"kind\":\"input\"}\n{\"kind\":\"end\"}\n"));
    assert!(!ends(b"{\"kind\":\"end\"}\n{\"kind\":\"input\"}\n"));
    assert!(!ends(b"{\"kind\":\"end\"}") && !ends(b"") && !ends(b"\n"));
}
