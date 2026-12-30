//! A table as its party program sees it: messages in, messages out, over real
//! pipes and with the program's own loop.

use baylee_cards_pool as _;
use baylee_core::preset::RoomSetup;
use baylee_engine::choice::PlayerAction;
use baylee_engine_table::{Stopped, engine, run};
use baylee_party_wire::room::{Refusal, SentDeck};
use baylee_party_wire::table::{
    FromTable, Judged, MESSAGE_BYTES, Message, Player, Seated, Start, ToTable,
};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use baylee_view::{GameStatic, LogEvent, LogTail};
use prost::Message as _;
use std::io::{PipeReader, PipeWriter, Read};
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;
use std::time::Duration;

/// Longer than anything here takes on a machine full of other work.
const PATIENCE: Duration = Duration::from_secs(120);

/// The party program's end of one table.
struct Party {
    to: Option<PipeWriter>,
    from: Receiver<Message<FromTable>>,
    table: JoinHandle<Result<(), Stopped>>,
    gone: Receiver<()>,
    record: Vec<u8>,
}

impl Party {
    /// A table that was not greeted yet.
    fn silent() -> Self {
        let (input, to) = std::io::pipe().unwrap();
        let (mut from, output) = std::io::pipe().unwrap();
        let (left, gone) = channel();
        let table = std::thread::spawn(move || {
            run(
                input,
                output,
                baylee_gamehost::HostForesight::default(),
                move || {
                    let _ = left.send(());
                },
            )
        });
        let (sender, messages) = channel();
        std::thread::spawn(move || {
            while let Some(message) = read(&mut from) {
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        Self {
            to: Some(to),
            from: messages,
            table,
            gone,
            record: Vec::new(),
        }
    }

    fn open() -> Self {
        let mut party = Self::silent();
        party.say(ToTable::Hello(engine()));
        assert_eq!(party.said(), FromTable::Hello(engine()));
        party
    }

    fn send(&mut self, message: &Message<ToTable>) {
        baylee_worker::frame::write(
            self.to.as_mut().expect("an open pipe"),
            &message.write().unwrap(),
            MESSAGE_BYTES,
        )
        .unwrap();
    }

    fn say(&mut self, said: ToTable) {
        self.send(&Message::Said(said));
    }

    /// The next word that is no frame and no record.
    fn said(&mut self) -> FromTable {
        loop {
            match self.from.recv_timeout(PATIENCE).expect("the table answers") {
                Message::Said(said) => return said,
                Message::Record(piece) => self.record.extend(piece),
                Message::Frame { .. } | Message::Work(_) => {}
            }
        }
    }

    /// The next frame for `seat` that `wanted` takes.
    fn frame<T>(&mut self, seat: u8, wanted: impl Fn(Msg) -> Option<T>) -> T {
        loop {
            match self.from.recv_timeout(PATIENCE).expect("the table plays") {
                Message::Frame { seat: to, frame } if to == seat => {
                    let msg = Envelope::decode(&frame[..]).unwrap().msg.unwrap();
                    if let Some(found) = wanted(msg) {
                        return found;
                    }
                }
                Message::Record(piece) => self.record.extend(piece),
                Message::Frame { .. } | Message::Work(_) => {}
                Message::Said(said) => panic!("the game ended early: {said:?}"),
            }
        }
    }

    fn seat_says(&mut self, seat: u8, msg: Msg) {
        self.send(&Message::Frame {
            seat,
            frame: Envelope { msg: Some(msg) }.encode_to_vec(),
        });
    }

    fn act(&mut self, seat: u8, action: &PlayerAction) {
        self.seat_says(
            seat,
            Msg::PlayerAction(v1::PlayerActionMsg {
                game_id: String::new(),
                seat_token: String::new(),
                action: baylee_core::wire::encode(action),
            }),
        );
    }

    /// Sits down the way a client does.
    fn sit(&mut self, seat: u8) {
        self.say(ToTable::Attached { seat });
        self.seat_says(seat, Msg::SeatReady(v1::SeatReady {}));
    }

    fn read(&mut self, deck: u32, sent: SentDeck) -> FromTable {
        self.say(ToTable::Read {
            deck,
            sent: Box::new(sent),
        });
        self.said()
    }

    /// Deals a game of these chairs, each with sixty forests.
    fn deal(&mut self, players: &[Player]) {
        assert!(matches!(
            self.read(1, forests()),
            FromTable::Read { deck: 1, cards: 60 }
        ));
        self.say(ToTable::Start(Box::new(start(players))));
        assert_eq!(self.said(), FromTable::Dealt);
    }

    /// Closes the pipe and waits for the table to end.
    fn close(mut self) -> Result<(), Stopped> {
        self.to = None;
        self.gone.recv_timeout(PATIENCE).expect("it notices");
        self.table.join().unwrap()
    }
}

fn read(from: &mut PipeReader) -> Option<Message<FromTable>> {
    let bytes = baylee_worker::frame::read(from, MESSAGE_BYTES).ok()?;
    Some(Message::read(bytes).unwrap())
}

fn rows(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|&row| row.to_owned()).collect()
}

fn forests() -> SentDeck {
    SentDeck {
        name: "Forests".to_owned(),
        format: String::new(),
        cards: rows(&["60 Forest"]),
        sideboard: vec![],
        commanders: vec![],
    }
}

fn person(name: &str) -> Player {
    Player::Person(name.to_owned())
}

fn start(players: &[Player]) -> Start {
    Start {
        game: uuid::Uuid::now_v7(),
        chairs: players
            .iter()
            .map(|player| Seated {
                deck: 1,
                player: player.clone(),
                team: None,
            })
            .collect(),
        setup: RoomSetup {
            starting_life: 20,
            ..RoomSetup::default()
        },
    }
}

#[test]
fn another_engine_is_told_which_this_is_and_not_served() {
    let mut party = Party::silent();
    let mut other = engine();
    other.view += 1;
    party.say(ToTable::Hello(other));
    assert_eq!(party.said(), FromTable::Hello(engine()));
    assert!(matches!(party.close(), Err(Stopped::OtherEngine)));
}

#[test]
fn a_deck_is_measured_before_it_is_expanded_and_named_by_its_first_fault() {
    let mut party = Party::open();
    let unread = |deck, why| FromTable::Unread { deck, why };
    let with = |cards: &[&str], sideboard: &[&str], commanders: &[&str]| SentDeck {
        cards: rows(cards),
        sideboard: rows(sideboard),
        commanders: rows(commanders),
        ..forests()
    };
    assert_eq!(
        party.read(1, with(&["1000000 Forest"], &[], &[])),
        unread(1, Refusal::DeckSize)
    );
    assert_eq!(
        party.read(2, with(&["Forest"], &[], &[])),
        unread(2, Refusal::DeckSize)
    );
    assert_eq!(
        party.read(3, with(&["1 Forest", "1 Nosuch Card"], &[], &[])),
        unread(3, Refusal::DeckCard(1))
    );
    assert_eq!(
        party.read(4, with(&["1 Forest"], &["1 Nosuch Card"], &[])),
        unread(4, Refusal::DeckCard(1))
    );
    assert_eq!(
        party.read(5, with(&["1 Forest"], &["1 Forest"], &["Nosuch Card"])),
        unread(5, Refusal::DeckCard(2))
    );
    // A forest leads no deck.
    assert_eq!(
        party.read(6, with(&["1 Forest"], &[], &["Forest"])),
        unread(6, Refusal::DeckShape)
    );
    assert_eq!(
        party.read(7, forests()),
        FromTable::Read { deck: 7, cards: 60 }
    );
    // A refused deck was not kept, so nobody can start with it.
    party.say(ToTable::Start(Box::new(start(&[
        person("Mira"),
        person("Jonas"),
    ]))));
    assert_eq!(
        party.said(),
        FromTable::NotDealt {
            why: Refusal::NoDeck
        }
    );
    assert!(matches!(party.close(), Err(Stopped::Gone)));
}

#[test]
fn only_so_many_decks_are_kept() {
    let mut party = Party::open();
    for deck in 0..16 {
        assert!(matches!(
            party.read(deck, forests()),
            FromTable::Read { .. }
        ));
    }
    assert_eq!(
        party.read(16, forests()),
        FromTable::Unread {
            deck: 16,
            why: Refusal::Full
        }
    );
    party.say(ToTable::Forget { deck: 3 });
    assert!(matches!(party.read(16, forests()), FromTable::Read { .. }));
    assert!(matches!(party.close(), Err(Stopped::Gone)));
}

#[test]
fn a_deck_that_breaks_the_tables_format_is_told_and_not_refused() {
    let mut party = Party::open();
    let modern = |cards: &[&str]| SentDeck {
        format: "modern".to_owned(),
        cards: rows(cards),
        ..forests()
    };
    assert!(matches!(
        party.read(1, modern(&["60 Forest"])),
        FromTable::Read { .. }
    ));
    assert!(matches!(
        party.read(2, modern(&["10 Forest"])),
        FromTable::Read { .. }
    ));
    let chair = |deck| Judged { deck, team: None };
    party.say(ToTable::Judge {
        round: 9,
        chairs: vec![chair(Some(1)), chair(Some(2)), chair(None)],
        setup: Box::new(RoomSetup::default()),
        lead: Some(0),
    });
    let FromTable::Judged { round, warnings } = party.said() else {
        panic!("a judgement");
    };
    assert_eq!((round, warnings.len()), (9, 3));
    assert!(
        !warnings[1].as_ref().unwrap().problems.is_empty(),
        "ten cards are no Modern deck"
    );
    assert_eq!(warnings[2], None);
    assert!(matches!(party.close(), Err(Stopped::Gone)));
}

#[test]
fn a_lan_table_records_the_modes_it_dealt_locally() {
    let mut party = Party::open();
    assert!(matches!(party.read(1, forests()), FromTable::Read { .. }));
    let mut order = start(&[person("Mira"), Player::House("novice".into())]);
    order.setup.modes = baylee_core::preset::TableModes::supported();
    party.say(ToTable::Start(Box::new(order)));
    assert_eq!(party.said(), FromTable::Dealt);
    party.sit(0);
    party.frame(0, |msg| matches!(msg, Msg::ChoiceRequest(_)).then_some(()));
    party.act(0, &PlayerAction::MulliganKeep);
    party.frame(0, |msg| matches!(msg, Msg::StateDelta(_)).then_some(()));
    party.act(0, &PlayerAction::Concede);
    assert_eq!(party.said(), FromTable::Over);
    let mut record = Vec::new();
    flate2::read::MultiGzDecoder::new(&party.record[..])
        .read_to_end(&mut record)
        .unwrap();
    party.close().unwrap();
    let replayed = baylee_gamehost::record::replay_exact_with_detection::<
        baylee_engine::engine::NoLoopDetection,
    >(&record)
    .unwrap();
    assert!(replayed.engine.state().planar.is_some());
    let text = std::str::from_utf8(&record).unwrap();
    assert!(text.lines().next().unwrap().contains("\"five_lands\":true"));
}

#[test]
fn a_person_and_the_house_play_to_the_end_and_the_record_is_whole() {
    let mut party = Party::open();
    party.deal(&[person("Mira"), Player::House("novice".to_owned())]);
    party.sit(0);
    let names = party.frame(0, |msg| match msg {
        Msg::GameStatic(told) => {
            let told: GameStatic = baylee_core::wire::decode(&told.statics).unwrap();
            Some(told.seats.into_iter().map(|seat| seat.display_name))
        }
        _ => None,
    });
    assert_eq!(names.collect::<Vec<_>>(), ["Mira", "House AI"]);
    party.frame(0, |msg| matches!(msg, Msg::ChoiceRequest(_)).then_some(()));
    party.act(0, &PlayerAction::MulliganKeep);
    party.frame(0, |msg| matches!(msg, Msg::StateDelta(_)).then_some(()));
    party.act(0, &PlayerAction::Concede);
    assert_eq!(party.said(), FromTable::Over);
    let mut record = Vec::new();
    flate2::read::MultiGzDecoder::new(&party.record[..])
        .read_to_end(&mut record)
        .expect("the pieces are one record");
    assert!(record.len() > 1_000, "{}", record.len());
    // What a guest still sends does not hold the table's end up.
    party.act(0, &PlayerAction::Concede);
    party.close().unwrap();
}

#[test]
fn nothing_a_guest_sends_ends_the_table() {
    let mut party = Party::open();
    party.deal(&[person("Mira"), person("Jonas")]);
    party.sit(0);
    party.sit(1);
    party.frame(1, |msg| matches!(msg, Msg::ChoiceRequest(_)).then_some(()));
    for frame in [
        vec![],
        vec![0xff; 64 * 1024],
        b"GET / HTTP/1.1\r\n\r\n".to_vec(),
        Envelope {
            msg: Some(Msg::CloseGame(v1::CloseGame::default())),
        }
        .encode_to_vec(),
        Envelope {
            msg: Some(Msg::GameSetup(v1::GameSetup::default())),
        }
        .encode_to_vec(),
        Envelope {
            msg: Some(Msg::SeatDetached(v1::SeatDetached {
                seat: 0,
                left: true,
            })),
        }
        .encode_to_vec(),
        Envelope {
            msg: Some(Msg::PlayerAction(v1::PlayerActionMsg {
                action: vec![0xff; 4096],
                ..v1::PlayerActionMsg::default()
            })),
        }
        .encode_to_vec(),
    ] {
        party.send(&Message::Frame { seat: 1, frame });
    }
    // A seat that is not at the table is nobody's.
    party.send(&Message::Frame {
        seat: 200,
        frame: vec![1, 2, 3],
    });
    party.act(1, &PlayerAction::MulliganKeep);
    party.act(0, &PlayerAction::MulliganKeep);
    // The game went on for the other player: the first turn begins after both kept.
    party.frame(0, |msg| match msg {
        Msg::StateDelta(delta) if !delta.log.is_empty() => {
            let tail: LogTail = baylee_core::wire::decode(&delta.log).unwrap();
            let mut entries = tail.entries.into_iter();
            entries
                .any(|entry| matches!(entry.event, LogEvent::TurnStarted { .. }))
                .then_some(())
        }
        _ => None,
    });
    assert!(matches!(party.close(), Err(Stopped::Gone)));
}

#[test]
fn the_table_ends_with_its_party_even_unasked() {
    let mut party = Party::open();
    party.deal(&[person("Mira"), Player::House("novice".to_owned())]);
    assert!(matches!(party.close(), Err(Stopped::Gone)));
    let mut party = Party::open();
    // Out of turn: a game that was never dealt has no seats.
    party.say(ToTable::Attached { seat: 0 });
    assert!(matches!(party.close(), Err(Stopped::OutOfTurn)));
}
