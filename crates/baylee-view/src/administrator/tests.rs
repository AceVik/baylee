use super::*;
use crate::game_static::{Finish, PrintEntry};
use baylee_core::ids::CardIndex;
use std::fmt::Write as _;

fn hidden(n: u16) -> HiddenCard {
    HiddenCard {
        id: ObjectId::new(u32::from(n), 0),
        card: Some(CardIdentity {
            index: CardIndex::new(u32::from(n) + 1000),
            print: PrintRef::new(n),
            face: 0,
        }),
        token: None,
        name: format!("secret {n}").into(),
        mana_value: 3,
        colors: ColorSet::default(),
        types: TypeSet::CREATURE,
        commander: false,
    }
}

fn seat(player: u8, hand: &[u16], library: &[u16]) -> HiddenSeat {
    let pile = |cards: &[u16]| cards.iter().copied().map(hidden).collect();
    HiddenSeat {
        player: PlayerId::new(player),
        role: None,
        hand: pile(hand),
        library: pile(library),
        sideboard: Vec::new(),
    }
}

fn table() -> AdministratorView {
    AdministratorView {
        seq: 4,
        seats: vec![seat(0, &[1, 2], &[3, 4, 5]), seat(1, &[6], &[7, 8])],
        face_down: vec![hidden(9)],
        asked: vec![AskedSeat {
            player: PlayerId::new(1),
            waited_ms: 250,
        }],
    }
}

#[allow(clippy::unnecessary_wraps)] // the shape `AdministratorSender::next` asks for
fn print(at: PrintRef) -> Option<PrintEntry> {
    Some(PrintEntry {
        scryfall_id: format!("print-{}", at.get()),
        lang: "EN".into(),
        finish: Finish::Normal,
    })
}

/// Sends `view` as the answer to question `question` of seat 1.
fn send(
    sender: &mut AdministratorSender,
    view: &AdministratorView,
    question: u64,
) -> Option<Vec<u8>> {
    sender.next(view.clone(), vec![(PlayerId::new(1), question)], print)
}

fn read(reader: &mut AdministratorReader, frame: &[u8]) -> AdministratorView {
    reader
        .read(ADMINISTRATOR_VERSION, frame)
        .expect("the frame reads")
        .expect("and is not passed over")
        .clone()
}

/// The reader holds what the sender was given after every frame, and a frame
/// carries the piles that changed and no other.
#[test]
fn a_reader_follows_the_table_from_the_piles_that_changed() {
    let (mut sender, mut reader) = (
        AdministratorSender::default(),
        AdministratorReader::default(),
    );
    let mut view = table();
    let whole = send(&mut sender, &view, 1).expect("the first frame says everything");
    assert_eq!(read(&mut reader, &whole), view);
    assert_eq!(
        reader.prints().len(),
        9,
        "every hidden card has its picture"
    );

    // A draw: the top of seat 0's library comes to its hand.
    view.seq = 5;
    let drawn = view.seats[0].library.remove(0);
    view.seats[0].hand.push(drawn);
    let drew = send(&mut sender, &view, 2).expect("a draw is news");
    assert_eq!(read(&mut reader, &drew), view);
    assert!(
        drew.len() < whole.len() / 2,
        "seat 1 and the prints stay home"
    );
    assert_eq!(reader.prints().len(), 9);

    // The blank is turned up, and a seat's last card leaves its hand.
    view.face_down.clear();
    view.seats[1].hand.clear();
    let turned = send(&mut sender, &view, 2).expect("so is a card turned up");
    assert_eq!(read(&mut reader, &turned), view);

    // Whoever is asked now, about a new question.
    view.asked.clear();
    let asked = send(&mut sender, &view, 3).expect("so is a new question");
    assert_eq!(read(&mut reader, &asked), view);
}

/// Time passing is not news: a seat waited for a second longer, or a view of
/// the table that hides the same cards, sends nothing.
#[test]
fn nothing_is_sent_when_nothing_hidden_changed() {
    let mut sender = AdministratorSender::default();
    let mut view = table();
    assert!(send(&mut sender, &view, 1).is_some());
    view.seq += 1;
    view.asked[0].waited_ms += 1_000;
    assert_eq!(send(&mut sender, &view, 1), None);
    assert!(send(&mut sender, &view, 2).is_some(), "a question is");
}

/// One stream serves everybody: who holds it goes on with the frame that
/// begins it anew for a newcomer, and the newcomer passes over what was meant
/// for the others before it.
#[test]
fn a_stream_begun_anew_serves_both_who_came_and_who_was_there() {
    let mut sender = AdministratorSender::default();
    let (mut first, mut second) = (
        AdministratorReader::default(),
        AdministratorReader::default(),
    );
    let mut view = table();
    read(&mut first, &send(&mut sender, &view, 1).expect("whole"));
    view.seats[0].hand.pop();
    let patch = send(&mut sender, &view, 2).expect("a patch");
    assert_eq!(second.read(ADMINISTRATOR_VERSION, &patch), Ok(None));
    read(&mut first, &patch);
    sender.forget();
    let anew = send(&mut sender, &view, 2).expect("whole again");
    for reader in [&mut first, &mut second] {
        assert_eq!(read(reader, &anew), view);
        assert_eq!(reader.prints().len(), 8, "the prints begin anew too");
    }
}

/// A frame that did not come is noticed once, and nothing stale is shown on.
#[test]
fn a_missing_frame_loses_everything_until_the_stream_begins_anew() {
    let (mut sender, mut reader) = (
        AdministratorSender::default(),
        AdministratorReader::default(),
    );
    let mut view = table();
    read(&mut reader, &send(&mut sender, &view, 1).expect("whole"));
    assert!(send(&mut sender, &view, 2).is_some(), "this one is lost");
    view.face_down.clear();
    let next = send(&mut sender, &view, 3).expect("the one after it");
    assert_eq!(
        reader.read(ADMINISTRATOR_VERSION, &next),
        Err(AdministratorLost::Gap)
    );
    assert_eq!(reader.view(), None);
    let later = send(&mut sender, &view, 4).expect("and one more");
    assert_eq!(reader.read(ADMINISTRATOR_VERSION, &later), Ok(None));
}

#[test]
fn a_layout_of_another_build_is_refused_and_so_is_junk() {
    let (mut sender, mut reader) = (
        AdministratorSender::default(),
        AdministratorReader::default(),
    );
    let whole = send(&mut sender, &table(), 1).expect("whole");
    read(&mut reader, &whole);
    assert_eq!(
        reader.read(ADMINISTRATOR_VERSION + 1, &whole),
        Err(AdministratorLost::Layout(ADMINISTRATOR_VERSION + 1))
    );
    assert_eq!(reader.view(), None);
    for cut in 0..whole.len() {
        assert!(matches!(
            reader.read(ADMINISTRATOR_VERSION, &whole[..cut]),
            Err(AdministratorLost::Unreadable(_))
        ));
        assert_eq!(reader.view(), None);
    }
}

/// A line in a log prints these types by accident sooner or later, so none of
/// them says a name, a card or a printing when it is printed.
#[test]
fn none_of_it_names_a_card_when_it_is_printed() {
    let (mut sender, mut reader) = (
        AdministratorSender::default(),
        AdministratorReader::default(),
    );
    let view = table();
    let whole = send(&mut sender, &view, 1).expect("whole");
    read(&mut reader, &whole);
    let frame: AdministratorFrame = baylee_core::wire::decode(&whole).expect("a frame");
    for printed in [
        format!("{view:#?}"),
        format!("{:?}", view.seats),
        format!("{:?}", view.face_down),
        format!("{frame:#?}"),
        format!("{sender:#?}"),
        format!("{reader:#?}"),
    ] {
        for hidden in ["secret", "print-", "CardIndex", "PrintRef"] {
            assert!(!printed.contains(hidden), "{hidden} in {printed}");
        }
    }
}

#[test]
fn a_deal_stays_with_its_seat_on_patches_and_out_of_debug() {
    use baylee_core::preset::Role;
    let (mut sender, mut reader) = (
        AdministratorSender::default(),
        AdministratorReader::default(),
    );
    let mut view = table();
    view.seats[0].role = Some(Role::Traitor);
    view.seats[1].role = Some(Role::Peasant);
    let whole = send(&mut sender, &view, 1).unwrap();
    assert_eq!(reader.read(1, &whole), Err(AdministratorLost::Layout(1)));
    assert_eq!(read(&mut reader, &whole), view);
    view.seats[0].hand.clear();
    assert_eq!(
        read(&mut reader, &send(&mut sender, &view, 2).unwrap()),
        view
    );
    view.seats.swap(0, 1);
    assert_eq!(
        read(&mut reader, &send(&mut sender, &view, 2).unwrap()),
        view
    );
    assert!(!format!("{reader:?}").contains("Traitor"));
    assert!(!format!("{:?}", view.seats).contains("Traitor"));
}

/// The bytes of a small frame, written down beside the layout's number. When
/// they move, a game that runs on the engine of before speaks another layout
/// than this build reads: raise [`ADMINISTRATOR_VERSION`] and record both.
#[test]
fn the_layout_is_what_its_number_says() {
    const RECORDED: (u32, &str) = (
        2,
        "000402000102010100030000010101e907010000087365637265742031030002010101010201ea07\
         020000087365637265742032030002000102010301eb0703000008736563726574203303\
         00020001020901f107090000087365637265742039030002000a00010c09736563726574\
         203130030002000101fa010401077072696e742d3102454e0002077072696e742d320245\
         4e0003077072696e742d3302454e0009077072696e742d3902454e00",
    );
    let mut view = AdministratorView {
        seats: vec![seat(0, &[1], &[]), seat(1, &[], &[2])],
        ..table()
    };
    view.seats[0].hand[0].commander = true;
    view.seats[0].role = Some(baylee_core::preset::Role::Traitor);
    view.seats[1].role = Some(baylee_core::preset::Role::Baron);
    view.seats[1].sideboard = vec![hidden(3)];
    view.face_down.push(HiddenCard {
        card: None,
        token: Some(12),
        ..hidden(10)
    });
    let bytes = send(&mut AdministratorSender::default(), &view, 1).expect("whole");
    let hex = bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    });
    assert_eq!((ADMINISTRATOR_VERSION, hex.as_str()), RECORDED);
}
