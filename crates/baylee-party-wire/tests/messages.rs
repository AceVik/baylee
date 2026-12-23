//! Every message comes out as it went in, and what does not belong is refused.

#[allow(dead_code, reason = "each test binary uses its share")]
mod samples;

use baylee_party_wire::door::{self, FromGuest, FromHost, Hello, Standing};
use baylee_party_wire::find::{Answer, PACKET, Question};
use baylee_party_wire::host::FromParty;
use baylee_party_wire::limits::{ASK_BYTES, CHAIRS, DOOR_BYTES, PEOPLE, TELL_BYTES};
use baylee_party_wire::opening::{Opening, Reply};
use baylee_party_wire::room::{Ask, DeckState, Request, SentDeck, Sitter, Tell};
use baylee_party_wire::table::{FromTable, Message, ToTable};
use baylee_party_wire::{Broken, Versions};
use samples::{at_the_door, deck, id, openings, packets, party, requests, tells, versions};

#[test]
fn every_message_comes_out_as_it_went_in() {
    let mut read = [0; 2];
    for bytes in at_the_door() {
        let head = *bytes.first_chunk::<{ door::HEAD }>().unwrap();
        let body = &bytes[door::HEAD..];
        assert_eq!(door::length(head), Ok(body.len()));
        if let Ok(said) = FromHost::read(head[0], body) {
            assert_eq!(said.write(), bytes);
            read[0] += 1;
        }
        if let Ok(said) = FromGuest::read(head[0], body) {
            assert_eq!(said.write(), bytes);
            read[1] += 1;
        }
    }
    assert!(read[0] >= 9 && read[1] >= 2, "{read:?}");
    for bytes in openings() {
        let opening = Opening::read(bytes.first_chunk().unwrap()).unwrap();
        assert_eq!(opening.write().as_slice(), bytes);
    }
    let packets = packets();
    assert_eq!(Question::read(&packets[0]).unwrap().write(), *packets[0]);
    assert_eq!(Answer::read(&packets[1]).unwrap().write(), *packets[1]);
    for request in requests() {
        assert_eq!(Request::read(&request.write()), Ok(request));
    }
    for tell in tells() {
        assert_eq!(Tell::read(&tell.write()), Ok(tell));
    }
}

#[test]
fn a_question_is_as_long_as_its_answer() {
    assert!(packets().iter().all(|packet| packet.len() == PACKET));
    assert_eq!(Question::read(&packets()[1]), Err(Broken));
    assert_eq!(Answer::read(&packets()[0]), Err(Broken));
    let mut longer = packets()[0].clone();
    longer.push(0);
    assert_eq!(Question::read(&longer), Err(Broken));
    // Nothing rides along in the padding.
    let mut filled = packets()[0].clone();
    *filled.last_mut().unwrap() = 1;
    assert_eq!(Question::read(&filled), Err(Broken));
}

#[test]
fn a_length_is_refused_before_anything_behind_it_is_read() {
    assert_eq!(door::length([1, 0, 0]), Err(Broken));
    let over = u16::try_from(DOOR_BYTES + 1).unwrap().to_be_bytes();
    assert_eq!(door::length([1, over[0], over[1]]), Err(Broken));
    assert_eq!(door::length([1, 0xff, 0xff]), Err(Broken));
    assert_eq!(FromGuest::read(1, &vec![0; DOOR_BYTES + 1]), Err(Broken));
    assert_eq!(FromHost::read(2, &[]), Err(Broken));
}

#[test]
fn a_guest_cannot_spell_what_only_the_host_may_ask() {
    for order in [
        r#"{"id":1,"ask":{"start":{"table":"0193f000-0000-7000-8000-000000000002"}}}"#,
        r#"{"id":1,"ask":{"remove":{"person":2}}}"#,
        r#"{"id":1,"ask":"end"}"#,
        r#"{"id":1,"ask":"unlock"}"#,
        r#"{"id":1,"ask":{"team":{"table":"0193f000-0000-7000-8000-000000000002","chair":0,"team":1}}}"#,
    ] {
        assert_eq!(Request::read(order), Err(Broken), "{order}");
    }
}

#[test]
fn a_field_nobody_knows_is_refused() {
    for frame in [
        r#"{"id":1,"ask":{"stand":{"table":"0193f000-0000-7000-8000-000000000002","person":1}}}"#,
        r#"{"id":1,"as":2,"ask":{"stand":{"table":"0193f000-0000-7000-8000-000000000002"}}}"#,
    ] {
        assert_eq!(Request::read(frame), Err(Broken), "{frame}");
    }
}

#[test]
fn the_largest_deck_fits_into_one_request() {
    // 32 rows of the longest kind, every byte of which JSON escapes.
    let row = "\"".repeat(4094);
    let sent = SentDeck {
        cards: vec![format!("1 {row}"); 32],
        sideboard: vec![],
        ..deck()
    };
    assert_eq!(sent.measured(), Ok(()));
    let request = Request {
        id: u32::MAX,
        ask: Ask::Deck {
            table: id(2),
            deck: Box::new(sent),
        },
    };
    let frame = request.write();
    assert!(frame.len() <= ASK_BYTES, "{}", frame.len());
    assert_eq!(Request::read(&frame), Ok(request));
    assert_eq!(Request::read(&" ".repeat(ASK_BYTES + 1)), Err(Broken));
}

#[test]
fn a_full_party_fits_into_one_message() {
    let mut full = party();
    let table = &mut full.tables[0];
    table.chairs = vec![table.chairs[1].clone(); CHAIRS];
    let seat = &mut table.setup.seats[0];
    seat.permanents = vec!["\"".repeat(500); 32];
    seat.counters = vec![vec![seat.counters[0][0].clone(); 32]; 32];
    table.setup.seats = vec![table.setup.seats[0].clone(); CHAIRS];
    table.setup.validate(CHAIRS).unwrap();
    let one = Tell::Party(Box::new(full.clone())).write().len();
    // One table may be filled to every limit; eight of them may not at once,
    // which is why the host measures a table's settings before it takes them.
    assert!(one <= TELL_BYTES / 2, "{one}");
    assert!(Tell::read(&Tell::Party(Box::new(full)).write()).is_ok());
}

#[test]
fn a_hostile_host_cannot_draw_on_a_guests_screen() {
    let mut party = party();
    party.name = format!("a\u{202E}b\nc{}", "x".repeat(500));
    party.people[1].name = "\u{202E}<b>Mira</b>".to_owned();
    party.tables[0].chairs[2].sitter = Sitter::House(format!("\u{7}{}", "s".repeat(90)));
    if let DeckState::Chosen { name, format, .. } = &mut party.tables[0].chairs[1].deck {
        *name = format!("\u{2066}{}", "d".repeat(5000));
        *format = "\r\nf".to_owned();
    }
    let Ok(Tell::Party(party)) = Tell::read(&Tell::Party(Box::new(party)).write()) else {
        panic!("a party");
    };
    assert!(party.name.starts_with("abcx") && party.name.chars().count() == 48);
    assert_eq!(party.people[1].name, "b-Mira-b");
    assert_eq!(
        party.tables[0].chairs[2].sitter,
        Sitter::House("s".repeat(24))
    );
    let DeckState::Chosen { name, format, .. } = &party.tables[0].chairs[1].deck else {
        panic!("a deck");
    };
    assert_eq!((name.len(), format.as_str()), (64, "f"));
}

/// Where a message keeps the names of its first table's teams.
const TEAM_NAMES: &str = "/party/tables/0/team_names/labels";

/// Team names are read as strictly as they are given, and what is wrong with a
/// deck is a kind and numbers: the format is all the text a warning has.
#[test]
fn a_teams_name_and_a_decks_warning_carry_no_foreign_text() {
    let mut party = party();
    if let DeckState::Chosen { warning, .. } = &mut party.tables[0].chairs[1].deck {
        *warning = Some(baylee_cardtext::DeckWarning {
            format: format!("\u{202E}{}", "f".repeat(5000)),
            problems: vec![baylee_cardtext::Problem::LeadersNotTaken; 600],
            ..Default::default()
        });
    }
    let sent = Tell::Party(Box::new(party)).write();
    let Ok(Tell::Party(read)) = Tell::read(&sent) else {
        panic!("a party");
    };
    let DeckState::Chosen { warning, .. } = &read.tables[0].chairs[1].deck else {
        panic!("a deck");
    };
    let warning = warning.as_ref().unwrap();
    assert!(warning.format.len() < 100 && warning.format.starts_with('f'));
    assert_eq!(warning.problems.len(), 500);

    let mut sent: serde_json::Value = serde_json::from_str(&sent).unwrap();
    let mut named = |name: &str| {
        let names = sent
            .pointer_mut(TEAM_NAMES)
            .expect("a table has team names");
        *names = serde_json::json!([name]);
        Tell::read(&sent.to_string())
    };
    assert!(named("Reds").is_ok());
    for name in ["Re\u{202E}ds", "Re\u{7}ds", &"R".repeat(25)] {
        assert_eq!(named(name), Err(Broken), "{name:?}");
    }
}

#[test]
fn a_hostile_host_cannot_fill_a_guests_memory() {
    let read = |party| Tell::read(&Tell::Party(Box::new(party)).write());
    let mut many = party();
    many.people = vec![many.people[0].clone(); PEOPLE + 1];
    assert_eq!(read(many), Err(Broken));
    let mut many = party();
    many.tables[0].chairs = vec![many.tables[0].chairs[0].clone(); CHAIRS + 1];
    assert_eq!(read(many), Err(Broken));
    let mut many = party();
    many.tables = vec![many.tables[0].clone(); 9];
    assert_eq!(read(many), Err(Broken));
    assert_eq!(Tell::read(&" ".repeat(TELL_BYTES + 1)), Err(Broken));
    assert_eq!(Tell::read(&"[".repeat(100_000)), Err(Broken));
}

#[test]
fn what_opens_doors_is_not_printed() {
    let pass = "9, 9";
    for bytes in at_the_door() {
        let head = bytes[0];
        let body = &bytes[door::HEAD..];
        for said in [
            FromHost::read(head, body).map(|said| format!("{said:?}")),
            FromGuest::read(head, body).map(|said| format!("{said:?}")),
        ]
        .into_iter()
        .flatten()
        {
            assert!(!said.contains(pass), "{said}");
        }
    }
    let shown = baylee_party_wire::host::ShownCode("482 913".to_owned());
    assert!(!format!("{shown:?}").contains("482"));
}

#[test]
fn a_hello_keeps_to_its_message() {
    let hello = FromHost::Hello(Hello {
        versions: versions(),
        party: id(1),
        round: u64::MAX,
        standing: Standing::Wait(u16::MAX),
        name: "🧙".repeat(80),
        host: "x".repeat(80),
    })
    .write();
    let head = *hello.first_chunk().unwrap();
    assert_eq!(door::length(head), Ok(hello.len() - door::HEAD));
    let Ok(FromHost::Hello(hello)) = FromHost::read(1, &hello[door::HEAD..]) else {
        panic!("a hello");
    };
    // Cut at a character, never through one.
    assert_eq!((hello.name, hello.host), ("🧙".repeat(48), "x".repeat(24)));
    assert_eq!(Reply::read(0), Err(Broken));
}

#[test]
fn a_frame_passes_the_engines_pipe_unopened() {
    let frame = Message::<ToTable>::Frame {
        seat: 3,
        frame: vec![1, 2, 3],
    };
    let bytes = frame.write().unwrap();
    assert_eq!(bytes, [2, 3, 1, 2, 3]);
    assert_eq!(Message::read(bytes), Ok(frame));
    let piece = FromParty::Record {
        table: id(2),
        piece: vec![8; 9],
    };
    assert_eq!(FromParty::read(&piece.write().unwrap()), Ok(piece));
    assert_eq!(FromParty::read(&[3, 1, 2]), Err(Broken));
    let record = Message::<FromTable>::Record(vec![8; 9]);
    assert_eq!(Message::read(record.write().unwrap()), Ok(record));
    let work = Message::<FromTable>::Work(1);
    assert_eq!(Message::read(work.write().unwrap()), Ok(work));
    let said = Message::Said(FromTable::Read { deck: 1, cards: 99 });
    assert_eq!(Message::read(said.write().unwrap()), Ok(said));
    for broken in [vec![], vec![2], vec![5, 0], vec![4], vec![1, b'{']] {
        assert_eq!(Message::<FromTable>::read(broken), Err(Broken));
    }
}

#[test]
fn a_deck_travels_without_its_notes_and_a_row_is_looked_up_with_care() {
    let deck = SentDeck {
        name: "Green".into(),
        format: String::new(),
        cards: vec!["60 Forest # from Ana, give back".into()],
        sideboard: vec!["1 Forest # never".into(), "2 Forest".into()],
        commanders: vec!["Ruth".into()],
    };
    let ask = Ask::Deck {
        table: id(1),
        deck: Box::new(deck),
    };
    let written = Request { id: 1, ask }.write();
    for word in ["Ana", "never", "#"] {
        assert!(!written.contains(word), "{written}");
    }
    let Ask::Deck { deck: sent, .. } = Request::read(&written).unwrap().ask else {
        panic!("a deck");
    };
    assert_eq!(sent.cards, ["60 Forest"]);
    assert_eq!(sent.sideboard, ["1 Forest", "2 Forest"]);
    let rows: Vec<_> = (0..6).map(|number| sent.row(number)).collect();
    let all = ["60 Forest", "1 Forest", "2 Forest", "Ruth"].map(Some);
    assert_eq!(rows, [&all[..], &[None, None]].concat());
    assert_eq!(sent.row(u16::MAX), None);
    // Nor does a host keep one that another program sent.
    let noted = written.replace("60 Forest", "60 Forest # from Ana");
    let read = Request::read(&noted).unwrap();
    assert_eq!(read.write(), written);
}

#[test]
fn a_release_is_a_number_and_no_address() {
    for (release, fine) in [
        ("0.5.0", true),
        ("0.5.0-beta.2+g1a2b", true),
        ("https://x.invalid", false),
        ("x.invalid/0.5.0", false),
        ("0.5.0/../x", false),
        ("0.5.0@x", false),
        ("v0.5.0", false),
    ] {
        let hello = Hello {
            versions: Versions {
                release: release.into(),
                ..versions()
            },
            party: id(1),
            round: 1,
            standing: Standing::Open,
            name: "Party".into(),
            host: "Mira".into(),
        };
        let bytes = FromHost::Hello(hello).write();
        let read = FromHost::read(bytes[0], &bytes[door::HEAD..]);
        assert_eq!(read.is_ok(), fine, "{release}");
    }
}
