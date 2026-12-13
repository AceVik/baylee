//! The Mana-AI at the house's chairs (`session/mana.rs`,
//! `MANA-CLIENT-TESTPLAN.md` H5 and G11): every chair the house plays or
//! comes to play is seated with it once a table switches it on, none before;
//! its counts are the table's; a fork of the table pays with the planner and
//! counts nothing at the table.
use super::*;
use baylee_ai::mana::Payment;
use baylee_engine::engine::DeckKnowledge;

/// The chair the test drives (taken over), Allytifact.
const DRIVEN: PlayerId = PlayerId::new(0);
/// The house's chair, Victory.
const HOUSE: PlayerId = PlayerId::new(1);
/// The table's seed, and the fork's.
const SEED: u64 = 0x6511_5EED_0000_0005;

/// Allytifact (taken over) against Victory (the house), as
/// `tests/simulation.rs` builds it.
fn table() -> Session {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/acceptance-decks.txt"
    ))
    .expect("acceptance deck file");
    let allytifact =
        baylee_cards::decks::load_acceptance(&text, "Allytifact").expect("Allytifact loads");
    let victory = baylee_cards::decks::load_acceptance(&text, "Victory").expect("Victory loads");
    let preset = baylee_cards::decks::preset_for(SEED, &allytifact, &victory);
    let mut session = Session::new(&preset).expect("the table builds");
    assert!(session.take_over(DRIVEN));
    session
}

/// Whether the agent at `seat` has a Mana-AI; `None` at a human's chair.
fn seated(kind: Option<&SeatKind>) -> Option<bool> {
    match kind? {
        SeatKind::Ai(agent) | SeatKind::Driven(agent) | SeatKind::StandIn(agent) => {
            Some(agent.mana().is_some())
        }
        SeatKind::Human => None,
    }
}

/// One answer at `session`: the house's chairs by a pump, the driven one by
/// the default house answer.
fn step(session: &mut Session) {
    assert!(
        !matches!(session.pending(), Pending::GameOver(_)),
        "seed {SEED:#x}: the game ended"
    );
    if session.needs_pump() {
        session.pump_at_most(1);
        return;
    }
    let action = session
        .house_action(DRIVEN)
        .expect("the driven chair is asked");
    session
        .act_slice(DRIVEN, action, 0)
        .expect("the answer stands");
}

/// H5, the host half: `set_mana_payment` seats the Mana-AI at every chair
/// the house plays and at a stand-in sat down later; without it, none.
#[test]
fn set_mana_payment_seats_every_house_chair() {
    let human = PlayerId::new(0);
    let house = PlayerId::new(1);
    let mut plain = Session::new(&test_preset()).expect("a table");
    assert_eq!(seated(plain.seat_kind(house)), Some(false));
    assert!(plain.mana_counts().is_none());
    assert!(plain.stand_in(human));
    assert_eq!(seated(plain.seat_kind(human)), Some(false));
    assert!(plain.mana_counts().is_none());

    let mut on = Session::new(&test_preset()).expect("a table");
    on.set_mana_payment(Payment::Net);
    assert_eq!(seated(on.seat_kind(house)), Some(true));
    assert_eq!(
        seated(on.seat_kind(human)),
        None,
        "a human's chair has no agent"
    );
    assert!(on.stand_in(human));
    assert_eq!(seated(on.seat_kind(human)), Some(true), "the stand-in");
    assert!(on.mana_counts().is_some());
}

/// H5: the counts are `None` without the Mana-AI, and `Some` with
/// decisions once the house has paid for a spell.
#[test]
fn mana_counts_count_the_house_spells() {
    let mut plain = table();
    let mut on = table();
    on.set_mana_payment(Payment::Net);
    assert_eq!(seated(on.seat_kind(DRIVEN)), Some(true));
    assert_eq!(seated(on.seat_kind(HOUSE)), Some(true));
    assert_eq!(on.mana_counts().map(|counts| counts.decisions), Some(0));
    for _ in 0..4000 {
        if on.mana_counts().is_some_and(|counts| counts.decisions > 0) {
            for _ in 0..50 {
                step(&mut plain);
            }
            assert!(plain.mana_counts().is_none());
            return;
        }
        step(&mut on);
    }
    panic!("seed {SEED:#x}: the house paid for no spell");
}

/// G11, the host half: a fork of a table with the Mana-AI seats its house
/// chairs without it, and fifty house answers in the fork count nothing at
/// the table.
#[test]
fn forks_search_with_the_planner() {
    let mut session = table();
    session.set_mana_payment(Payment::Net);
    for _ in 0..4000 {
        let asked = session.mana_counts().expect("the Mana-AI").decisions > 0;
        let forkable = asked
            && session
                .view_for(DRIVEN)
                .is_some_and(|(pending, _)| matches!(pending, Pending::Priority { .. }))
            && session.fork_for(DRIVEN, DeckKnowledge::Known, SEED).is_ok();
        if forkable {
            break;
        }
        step(&mut session);
    }
    let before = session.mana_counts().expect("the Mana-AI");
    assert!(
        before.decisions > 0,
        "seed {SEED:#x}: the house paid for no spell"
    );
    let mut fork = session
        .fork_for(DRIVEN, DeckKnowledge::Known, SEED)
        .expect("the table forks");
    assert_eq!(seated(fork.seat_kind(HOUSE)), Some(false));
    assert_eq!(seated(fork.seat_kind(DRIVEN)), Some(false));
    let mut answers = 0;
    while answers < 50 && !matches!(fork.pending(), Pending::GameOver(_)) {
        if fork.needs_pump() {
            answers += fork.pump_at_most(1);
        } else {
            let action = fork
                .house_action(DRIVEN)
                .expect("the driven chair is asked");
            fork.act_slice(DRIVEN, action, 0)
                .expect("the house's answer stands");
            answers += 1;
        }
    }
    assert_eq!(answers, 50, "seed {SEED:#x}: the fork ended early");
    assert_eq!(
        session.mana_counts().expect("the Mana-AI").decisions,
        before.decisions,
        "seed {SEED:#x}: the fork asked the table's Mana-AI"
    );
}
