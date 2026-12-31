use super::*;
use baylee_core::card_metadata::DeckChoices;
use baylee_core::ids::PrintRef;
use baylee_core::preset::{DeckEntry, Finish, PrintInfo};
use baylee_engine::object::Status;
use baylee_engine::zone::ZoneLocation;
use baylee_view::{AdministratorReader, AdministratorView};
use std::collections::BTreeSet;

// ---- what an administrator sees (`docs/protocol/watching.md` §"What the
// administrator sees"): everything, and nobody else a word of it

/// One unseen watcher arrives, or fell behind, beside `count` spectators; the
/// other `unseen` were there. All of them want everything, or none.
pub(super) fn unseen_joins(
    runner: &mut EngineRunner,
    count: u32,
    unseen: u32,
    everything: bool,
) -> Vec<Envelope> {
    let changed = v1::SpectatorsChanged {
        count,
        joined: false,
        unseen,
        unseen_joined: true,
        unseen_everything: if everything { unseen } else { 0 },
    };
    let msg = Some(v1::envelope::Msg::SpectatorsChanged(changed));
    runner.handle(Envelope { msg }, &[])
}

/// What an administrator's frames leave them with.
#[derive(Default)]
pub(super) struct Administrator {
    reader: AdministratorReader,
    /// Their frames so far, as their socket hands them over.
    pub(super) frames: Vec<bytes::Bytes>,
}

impl Administrator {
    /// Takes what the engine has for them now. It is a batch of theirs alone.
    pub(super) fn listen(&mut self, runner: &mut EngineRunner) {
        for envelope in runner.administrators_frames() {
            let Some(v1::envelope::Msg::AdministratorFrame(frame)) = envelope.msg else {
                panic!("a frame for somebody else among the administrators'");
            };
            assert!(baylee_protocol::is_administrator_table(&frame.envelope));
            let inner = <Envelope as prost::Message>::decode(&frame.envelope[..]).unwrap();
            let Some(v1::envelope::Msg::AdministratorTable(table)) = inner.msg else {
                panic!("not an administrator's table");
            };
            self.reader
                .read(table.layout, &table.frame)
                .expect("the frame reads")
                .expect("and fits");
            self.frames.push(frame.envelope);
        }
    }

    pub(super) fn view(&self) -> &AdministratorView {
        self.reader.view().expect("they were told the table")
    }
}

/// Seat 0's cards and seat 1's: every name once in the whole game, so that one
/// found in a frame says whose card it is. The first four are the opening hand,
/// the first of those has foretell, and the last two are the sideboard. The
/// Ornithopter costs nothing, so it is the card that is laid open.
const NAMES: [[&str; 14]; 2] = [
    [
        "Behold the Multiverse",
        "Ornithopter",
        "Counterspell",
        "Serra Angel",
        "Llanowar Elves",
        "Shivan Dragon",
        "Dark Ritual",
        "Giant Growth",
        "Wrath of God",
        "Hypnotic Specter",
        "Sengir Vampire",
        "Mahamoti Djinn",
        "Lightning Bolt",
        "Disenchant",
    ],
    [
        "Saw It Coming",
        "Swords to Plowshares",
        "Healing Salve",
        "Grizzly Bears",
        "Hill Giant",
        "Craw Wurm",
        "Terror",
        "Shatter",
        "Tranquility",
        "Air Elemental",
        "Prodigal Sorcerer",
        "Fireball",
        "Sol Ring",
        "Stone Rain",
    ],
];

/// The printing of the `card`th card of `seat`: an id no other card has.
fn print_id(seat: usize, card: usize) -> uuid::Uuid {
    let n = u128::try_from(seat * 100 + card + 1).unwrap();
    uuid::Uuid::from_u128(0xA11C_0000_0000_4000_8000_0000_0000_0000 | n)
}

/// Two people whose decks share no card, with lands enough on the table to
/// foretell the first one of their hands.
fn singletons() -> GamePreset {
    let mut preset = two_humans(600);
    preset.prints = Vec::new();
    for (seat, names) in NAMES.iter().enumerate() {
        let mut entries: Vec<DeckEntry> = Vec::new();
        for (card, name) in names.iter().enumerate() {
            let print = PrintRef::new(u16::try_from(preset.prints.len()).unwrap());
            preset.prints.push(PrintInfo {
                scryfall_id: print_id(seat, card),
                lang: "en".into(),
                finish: Finish::Normal,
            });
            entries.push(DeckEntry {
                rule_print: None,
                choices: DeckChoices::default(),
                card: baylee_cards::decks::by_name(name).expect("a card of the pool"),
                print,
            });
        }
        let spec = &mut preset.seats[seat];
        spec.sideboard = entries.split_off(12);
        spec.deck = entries.split_off(4);
        spec.starting_hand = Some(entries);
        spec.commanders = Vec::new();
    }
    preset.prints.push(PrintInfo {
        scryfall_id: uuid::Uuid::from_u128(7),
        lang: "en".into(),
        finish: Finish::Normal,
    });
    let island = DeckEntry {
        rule_print: None,
        choices: DeckChoices::default(),
        card: baylee_cards::decks::by_name("Island").expect("an island"),
        print: PrintRef::new(28),
    };
    for seat in &mut preset.seats {
        seat.starting_battlefield = vec![island; 3];
    }
    preset
}

/// Whether `needle` is anywhere in `bytes`. Names and printings travel as the
/// text they are, whatever message they are in.
fn holds(bytes: &[u8], needle: &str) -> bool {
    bytes
        .windows(needle.len())
        .any(|window| window == needle.as_bytes())
}

/// The cards `(seat, card)` whose name or printing is in `bytes`.
fn named_in(bytes: &[u8]) -> BTreeSet<(usize, usize)> {
    let mut found = BTreeSet::new();
    for (seat, names) in NAMES.iter().enumerate() {
        for (card, name) in names.iter().enumerate() {
            if holds(bytes, name) || holds(bytes, &print_id(seat, card).to_string()) {
                found.insert((seat, card));
            }
        }
    }
    found
}

/// The cards that lie openly on the table now, read off the game itself.
fn lies_open(runner: &EngineRunner) -> BTreeSet<(usize, usize)> {
    let state = runner.session().expect("a game").state();
    let seats = [PlayerId::new(0), PlayerId::new(1)];
    let zones = [ZoneLocation::Battlefield, ZoneLocation::Stack]
        .into_iter()
        .chain(seats.map(ZoneLocation::Graveyard))
        .chain(seats.map(ZoneLocation::Exile));
    let mut open = BTreeSet::new();
    for id in zones.flat_map(|zone| state.zones.list(zone).iter()) {
        let object = state.object(*id).expect("it is there");
        if !object.status.contains(Status::FACE_DOWN) {
            let name = state.names.get(object.characteristics().name);
            open.extend(NAMES.iter().enumerate().filter_map(|(seat, names)| {
                let card = names.iter().position(|held| *held == name)?;
                Some((seat, card))
            }));
        }
    }
    open
}

/// What `seat` does next: foretells while it can, making the mana for it, casts
/// what costs nothing, and otherwise does what the clock would do for it.
fn next_move(runner: &EngineRunner, seat: u8) -> Option<PlayerAction> {
    let session = runner.session()?;
    if let Pending::Priority { player, legal } = session.pending()
        && player.get() == seat
    {
        if let Some(&card) = legal.foretellable.first() {
            return Some(PlayerAction::Foretell { card });
        }
        if let Some(&card) = legal.castable.first() {
            return Some(PlayerAction::CastSpell { card });
        }
        if !legal.unpaid_foretell.is_empty()
            && let Some(&source) = legal.mana_abilities.first()
        {
            return Some(PlayerAction::ActivateManaAbility { source });
        }
    }
    session.timeout_action(PlayerId::new(seat))
}

/// Every message to every socket of a game that an administrator watches, read
/// for the names and the printings of all the cards. A player finds their own
/// and what was laid open, a spectator what was laid open, and neither ever
/// finds another: not when they sit down, not as the game goes on, not when
/// they come back. The administrator finds every one.
#[test]
fn a_hidden_card_is_named_to_the_administrator_and_to_no_other_socket() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &singletons());
    let mut administrator = Administrator::default();
    // What was ever laid open, and what each socket was ever told: the two
    // seats' and the spectators'.
    let mut open = BTreeSet::new();
    let mut told: [BTreeSet<(usize, usize)>; 3] = Default::default();
    let mut messages = 0;
    let mut walk = |runner: &mut EngineRunner, out: Vec<Envelope>| {
        open.extend(lies_open(runner));
        for envelope in out {
            let (socket, bytes) = match envelope.msg {
                Some(v1::envelope::Msg::SeatFrame(frame)) => {
                    (usize::try_from(frame.seat).unwrap(), frame.envelope)
                }
                Some(v1::envelope::Msg::SpectatorFrame(frame)) => (2, frame.envelope),
                // The game's record, which goes to the gateway's store and to no
                // socket. The byte-for-byte test beside this one holds it.
                Some(v1::envelope::Msg::GameRecordChunk(_)) => continue,
                Some(v1::envelope::Msg::AdministratorFrame(_)) => {
                    panic!("an administrator's frame among everybody's")
                }
                other => panic!("a message this walk does not know: {other:?}"),
            };
            messages += 1;
            assert!(!baylee_protocol::is_administrator_table(&bytes));
            let found = named_in(&bytes);
            for card in &found {
                assert!(
                    card.0 == socket || open.contains(card),
                    "socket {socket} was told of {}",
                    NAMES[card.0][card.1]
                );
            }
            told[socket].extend(found);
        }
        administrator.listen(runner);
    };
    let out = unseen_joins(&mut runner, 1, 1, true);
    walk(&mut runner, out);
    let mut foretold = 0;
    for seat in [0, 1] {
        let out = sit(&mut runner, seat);
        walk(&mut runner, out);
    }
    for turn in 0..160_u32 {
        let seat = u8::try_from(turn % 2).unwrap();
        if let Some(action) = next_move(&runner, seat) {
            foretold += usize::from(matches!(action, PlayerAction::Foretell { .. }));
            let out = act(&mut runner, u32::from(seat), &action);
            walk(&mut runner, out);
        }
        // Somebody comes back, a spectator arrives, an administrator fell behind.
        if turn % 40 == 20 {
            for seat in [0, 1] {
                let out = attach(&mut runner, seat);
                walk(&mut runner, out);
            }
            let msg = v1::SpectatorsChanged {
                count: 1,
                joined: true,
                unseen: 1,
                unseen_joined: false,
                unseen_everything: 1,
            };
            let msg = Some(v1::envelope::Msg::SpectatorsChanged(msg));
            let out = runner.handle(Envelope { msg }, &[]);
            walk(&mut runner, out);
            let out = unseen_joins(&mut runner, 1, 1, true);
            walk(&mut runner, out);
        }
    }

    // The search is worth something: the names are found where they belong.
    assert!(messages > 100, "{messages} messages");
    assert_eq!(foretold, 2, "each foretold a card nobody else may look at");
    let all: BTreeSet<_> = (0..2)
        .flat_map(|seat| (0..14).map(move |card| (seat, card)))
        .collect();
    assert_eq!(named_in(&administrator.frames[0]), all, "all in one frame");
    for seat in 0..2 {
        assert!(told[seat].iter().filter(|card| card.0 == seat).count() > 12);
        assert!(!told[2].contains(&(seat, 0)), "a foretold card is hidden");
    }
    assert!(
        told[2].contains(&(0, 1)),
        "the spectator saw a card be cast"
    );
    assert!(told[1].contains(&(0, 1)), "and so did the opponent");
    assert!(told[2].len() < 20, "most cards never were");
    // Both foretold cards lie face down in exile, and the administrator reads
    // what they are.
    let mut blanks: Vec<&str> = administrator
        .view()
        .face_down
        .iter()
        .map(|card| card.name.as_str())
        .collect();
    blanks.sort_unstable();
    assert_eq!(blanks, ["Behold the Multiverse", "Saw It Coming"]);
}

/// The hands and the libraries an administrator reads are the ones the game
/// deals from: the card on top is the card that is drawn.
#[test]
fn the_administrator_reads_the_next_card_before_it_is_drawn() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &singletons());
    let mut administrator = Administrator::default();
    sit(&mut runner, 0);
    sit(&mut runner, 1);
    unseen_joins(&mut runner, 0, 1, true);
    administrator.listen(&mut runner);
    let mut draws = 0;
    for turn in 0..160_u32 {
        let before = administrator.view().clone();
        let seat = u8::try_from(turn % 2).unwrap();
        let Some(action) = next_move(&runner, seat) else {
            continue;
        };
        act(&mut runner, u32::from(seat), &action);
        administrator.listen(&mut runner);
        for (was, now) in before.seats.iter().zip(&administrator.view().seats) {
            if now.library.len() + 1 == was.library.len() {
                draws += 1;
                assert!(now.hand.iter().any(|card| card.id == was.library[0].id));
                assert_eq!(now.library, was.library[1..]);
            }
        }
    }
    assert!(draws > 3, "{draws} draws");
}

/// Whom the table waits for, and since when: counted from the question, also
/// when the administrator came long after it, and behind the curtain nobody has
/// been asked anything.
#[test]
fn an_administrator_is_told_who_is_asked_and_since_when() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &singletons());
    runner.tell_time(1_000);
    unseen_joins(&mut runner, 0, 1, true);
    let mut administrator = Administrator::default();
    administrator.listen(&mut runner);
    assert!(administrator.view().asked.is_empty(), "behind the curtain");
    unseen_joins(&mut runner, 0, 0, false);
    sit_both(&mut runner);
    keep_both(&mut runner);
    let begun = 1_000_000;
    runner.tell_time(begun);
    let seat = runner.session().unwrap().awaiting_seat().expect("asked");
    let action = next_move(&runner, seat.get()).expect("an answer");
    act(&mut runner, u32::from(seat.get()), &action);
    assert!(runner.administrators_frames().is_empty(), "nobody watches");

    runner.tell_time(begun + 7_000);
    unseen_joins(&mut runner, 0, 1, true);
    let mut late = Administrator::default();
    late.listen(&mut runner);
    let seat = runner.session().unwrap().awaiting_seat().expect("asked");
    let asked = &late.view().asked;
    assert_eq!(asked.len(), 1);
    assert_eq!((asked[0].player, asked[0].waited_ms), (seat, 7_000));

    // Time alone is no news, and the next question begins at nought.
    runner.tell_time(begun + 9_000);
    assert!(runner.administrators_frames().is_empty());
    let action = next_move(&runner, seat.get()).expect("an answer");
    act(&mut runner, u32::from(seat.get()), &action);
    late.listen(&mut runner);
    assert_eq!(late.view().asked[0].waited_ms, 0);
}

/// The table is built when the game moved, when a seat is asked anew or when
/// somebody comes, and in no pass of the loop between. Nothing is missed by it:
/// after every move of a whole game what they know is the table as it stands.
#[test]
fn the_hidden_table_is_built_when_it_moved_and_never_in_between() {
    let builds = |runner: &EngineRunner| runner.administrators.builds;
    let mut runner = EngineRunner::new();
    setup(&mut runner, &singletons());
    unseen_joins(&mut runner, 0, 1, true);
    let mut administrator = Administrator::default();
    administrator.listen(&mut runner);
    assert_eq!(builds(&runner), 1);
    sit_both(&mut runner);
    keep_both(&mut runner);
    administrator.listen(&mut runner);
    for turn in 0..160_u32 {
        let seat = turn % 2;
        let moved = next_move(&runner, u8::try_from(seat).unwrap());
        let before = builds(&runner);
        if let Some(action) = moved {
            act(&mut runner, seat, &action);
        }
        administrator.listen(&mut runner);
        assert!(builds(&runner) - before <= 1);
        let after = builds(&runner);
        for pass in 0..5 {
            runner.tell_time(1_000_000 + u64::from(turn * 10 + pass));
            assert!(runner.administrators_frames().is_empty());
        }
        assert_eq!(builds(&runner), after, "nothing moved");

        // The table from nothing, beside what they were told step by step.
        let session = runner.session().expect("a game");
        let whole = session
            .administrator_envelope(&mut baylee_view::AdministratorSender::default(), &[])
            .and_then(|envelope| envelope.msg);
        let Some(v1::envelope::Msg::AdministratorTable(whole)) = whole else {
            panic!("a table from nothing is a frame");
        };
        let mut fresh = AdministratorReader::default();
        let now = fresh.read(whole.layout, &whole.frame).expect("it reads");
        let (now, known) = (now.expect("a whole table"), administrator.view());
        assert_eq!(now.seats, known.seats, "turn {turn}");
        assert_eq!(now.face_down, known.face_down, "turn {turn}");
    }
    let before = builds(&runner);
    unseen_joins(&mut runner, 0, 2, true);
    administrator.listen(&mut runner);
    assert_eq!(builds(&runner), before + 1, "a new one wants all of it");
}

/// Everything goes only to those who asked for it, and to nobody after the last
/// of them went.
#[test]
fn nothing_hidden_is_built_for_a_watcher_who_did_not_ask() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &singletons());
    sit_both(&mut runner);
    assert!(runner.administrators_frames().is_empty());
    unseen_joins(&mut runner, 1, 2, false);
    assert!(runner.administrators_frames().is_empty());
    unseen_joins(&mut runner, 1, 1, true);
    assert_eq!(runner.administrators_frames().len(), 1);
    unseen_joins(&mut runner, 1, 0, false);
    act(&mut runner, 0, &PlayerAction::MulliganKeep);
    assert!(runner.administrators_frames().is_empty());
}
