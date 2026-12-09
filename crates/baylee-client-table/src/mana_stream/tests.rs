use super::*;
use baylee_protocol::mana::{Line, Paid, Route};

fn id(n: u32) -> ObjectId {
    ObjectId::new(n, 0)
}

fn tap(source: u32) -> manaplan::Step {
    manaplan::Step {
        source: id(source),
        tap: manaplan::Tap::Intrinsic,
        color: None,
        second: None,
    }
}

/// The action that taps `source` by its basic land type.
fn land(source: u32) -> PlayerAction {
    PlayerAction::ActivateManaAbility { source: id(source) }
}

const SPELL: u32 = 90;

fn opening(route: Route, suggestion: Vec<manaplan::Step>) -> Opening {
    Opening {
        paying: mana::Paying {
            what: Paid::Spell,
            object: Some(wire_id(id(SPELL))),
            card: Some(mana::Card {
                index: 9123,
                face: 0,
            }),
            mode: None,
            ability: None,
        },
        object: Some(id(SPELL)),
        route,
        offered: mana::Offered::Castable,
        cost: "{1}{G}".to_owned(),
        pool: [0; 6],
        life: 20,
        own_turn: true,
        suggestion,
        sources: Vec::new(),
        hand: Vec::new(),
    }
}

fn cast() -> PlayerAction {
    PlayerAction::CastSpell { card: id(SPELL) }
}

/// A stream the engine has told a line, as at any recorded table.
fn telling() -> ManaStream {
    let mut stream = ManaStream::default();
    stream.sent(&PlayerAction::MulliganKeep, false, 0);
    stream.told(&[(3, By::Seat)], 0);
    stream
}

fn payments(stream: &ManaStream) -> Vec<mana::Payment> {
    stream
        .batch()
        .map_or_else(Vec::new, |(_, lines)| lines)
        .into_iter()
        .filter_map(|line| match line {
            Line::Payment(payment) => Some(*payment),
            Line::Stray(_) => None,
        })
        .collect()
}

/// The record writes an object id as its `u32`, and so does the stream.
#[test]
fn an_object_id_is_written_as_the_record_writes_it() {
    let object = ObjectId::new(77, 2);
    assert_eq!(
        serde_json::to_value(object).unwrap(),
        serde_json::json!(wire_id(object))
    );
    assert_eq!(
        letters(&[ManaColor::Green, ManaColor::White, ManaColor::Green]),
        "GW"
    );
}

/// A table that never tells a record line keeps no stream: its payments
/// could not be joined to a record.
#[test]
fn a_table_that_tells_no_lines_keeps_no_stream() {
    let mut stream = ManaStream::default();
    stream.shown(opening(Route::TapFirst, vec![tap(1)]), 10);
    stream.sent(&land(1), false, 20);
    stream.sent(&cast(), false, 30);
    assert!(!stream.writes());
    assert!(!stream.paying());
    assert_eq!(stream.batch(), None);
}

/// The suggestion taken as it was: each tap and the cast carry the record
/// line the engine told the seat, the payment covers them, and its times
/// are counted from the suggestion.
#[test]
fn a_suggestion_paid_as_shown_is_taken_whole_with_its_lines() {
    let mut stream = telling();
    stream.shown(opening(Route::TapFirst, vec![tap(1), tap(2)]), 1_000);
    stream.pay(&[], 1_400);
    stream.sent(&land(1), false, 1_450);
    stream.told(&[(4, By::Seat)], 1_500);
    stream.sent(&land(2), false, 1_550);
    stream.told(&[(5, By::Seat)], 1_600);
    stream.sent(&cast(), false, 1_650);
    assert!(stream.paying(), "open until the cast's line is told");
    stream.told(&[(6, By::Seat)], 1_700);
    assert!(!stream.paying());
    let [payment] = payments(&stream).try_into().expect("one payment");
    assert_eq!(payment.after_n, Some(3));
    assert_eq!(
        payment
            .taps
            .iter()
            .map(|t| (t.n, t.how))
            .collect::<Vec<_>>(),
        [(Some(4), How::Plan), (Some(5), How::Plan)]
    );
    assert_eq!(payment.paid_n, Some([4, 6]));
    assert_eq!(payment.result, Outcome::TakenWhole);
    assert_eq!(payment.times.pay, Some(400));
    assert_eq!(payment.times.first_tap, Some(450));
    assert_eq!(payment.times.done, Some(650));
    assert_eq!(payment.times.first_touch, None);
    assert_eq!(payment.events[0].what, Happened::Shown);
}

/// The player struck a source and chose another: the suggestion was taken
/// and changed, the struck source and the hand's tap say how; a colour
/// answered other than the suggestion's makes its tap an edited one.
#[test]
fn a_suggestion_the_player_corrected_is_taken_changed() {
    let mut stream = telling();
    stream.shown(opening(Route::TapFirst, vec![tap(1), tap(2)]), 0);
    stream.edited(
        Happened::Strike {
            source: wire_id(id(2)),
        },
        300,
    );
    stream.edited(
        Happened::Stage {
            source: wire_id(id(5)),
        },
        500,
    );
    stream.pay(&[tap(5)], 800);
    stream.sent(&land(1), false, 810);
    stream.told(&[(4, By::Seat)], 820);
    stream.sent(&land(5), false, 830);
    stream.told(&[(5, By::Seat)], 840);
    stream.sent(&cast(), false, 850);
    stream.told(&[(6, By::Seat)], 860);
    let [payment] = payments(&stream).try_into().expect("one payment");
    assert_eq!(payment.result, Outcome::TakenChanged);
    assert_eq!(payment.struck, [wire_id(id(2))]);
    assert_eq!(payment.taps[1].how, How::Hand);
    assert_eq!(payment.times.first_touch, Some(300));

    let green = manaplan::Step {
        color: Some(ManaColor::Green),
        ..tap(1)
    };
    let mut colored = telling();
    colored.shown(opening(Route::TapFirst, vec![green]), 0);
    colored.sent(&land(1), false, 10);
    assert_eq!(
        colored.open.as_ref().unwrap().payment.taps[0].how,
        How::Plan,
        "a colour not said yet is no change"
    );
    colored.sent(&PlayerAction::ChooseColor(ManaColor::Blue), false, 20);
    let tap = colored.open.as_ref().unwrap().payment.taps[0];
    assert_eq!(
        tap.how,
        How::PlanEdited,
        "blue where the suggestion said green"
    );
    assert_eq!(tap.step.color, Some(mana::Color::U));
}

/// A window's taps go as one `PayWindow`: every tap carries its line, the
/// cast before it opens the payment's lines, and a refused window keeps the
/// payment open for the same taps to go again.
#[test]
fn a_window_paid_after_its_cast_carries_both_lines_and_survives_a_refusal() {
    let window = PlayerAction::PayWindow {
        steps: vec![
            PaymentStep::ActivateManaAbility { source: id(1) },
            PaymentStep::ActivateAbility {
                source: id(2),
                ability_index: 1,
            },
            PaymentStep::ChooseColor(ManaColor::Green),
        ],
    };
    let mut stream = telling();
    stream.shown(opening(Route::Window, vec![tap(1)]), 0);
    stream.sent(&cast(), false, 100);
    stream.told(&[(4, By::Seat)], 150);
    assert_eq!(
        stream.open.as_ref().unwrap().payment.route,
        Route::CastFirst,
        "a cast before its taps is a cast-first payment"
    );
    stream.sent(&PlayerAction::ChooseMode(0), false, 200);
    stream.told(&[(5, By::Seat)], 250);
    stream.pay(&[], 400);
    stream.sent(&window, false, 410);
    stream.refused(450);
    assert!(stream.paying(), "the window comes back with the draft");
    assert!(stream.open.as_ref().unwrap().payment.taps.is_empty());
    stream.sent(&window, false, 500);
    stream.told(&[(6, By::Seat)], 550);
    let [payment] = payments(&stream).try_into().expect("one payment");
    assert_eq!(
        payment.paid_n,
        Some([4, 6]),
        "the mode's line is not the payment's"
    );
    assert!(payment.taps.iter().all(|t| t.n == Some(6)));
    assert_eq!(payment.taps[1].step.color, Some(mana::Color::G));
    assert_eq!(payment.taps[1].step.tap, mana::TapWay::Ability(1));
    assert_eq!(payment.taps[0].how, How::Plan);
    assert_eq!(
        payment.taps[1].how,
        How::Replanned,
        "neither suggested nor chosen: the draft's own"
    );
    assert!(payment.events.iter().any(|e| e.what == Happened::Refused));
}

/// A cast taken back ends its payment as called off; the clock answering
/// for the seat moves no tap's line; the lines of what the payment sent and
/// were not told yet stay out of the next payment.
#[test]
fn a_cast_taken_back_is_cancelled_and_its_lines_stay_its_own() {
    let mut stream = telling();
    stream.shown(opening(Route::TapFirst, vec![tap(1)]), 0);
    stream.sent(&land(1), false, 10);
    stream.told(&[(4, By::Clock)], 20);
    assert_eq!(stream.open.as_ref().unwrap().payment.taps[0].n, None);
    stream.told(&[(5, By::Seat)], 30);
    stream.sent(&land(2), false, 35);
    stream.sent(&PlayerAction::CancelCast, false, 40);
    stream.shown(opening(Route::TapFirst, vec![tap(3)]), 50);
    stream.told(&[(6, By::Seat), (7, By::Seat)], 60);
    stream.sent(&land(3), false, 70);
    stream.told(&[(8, By::Seat)], 80);
    stream.sent(&cast(), false, 90);
    stream.told(&[(9, By::Seat)], 100);
    let [first, second] = payments(&stream).try_into().expect("two payments");
    assert_eq!(first.result, Outcome::Cancelled);
    assert_eq!(first.taps[0].n, Some(5));
    assert_eq!(second.taps[0].n, Some(8), "not the cancelled tap's 6 or 7");
    assert_eq!(second.paid_n, Some([8, 9]));
}

/// A tap for no payment is a stray line, held back until the engine tells
/// its line; a payment's suggestion shown again before the player touched
/// it is the one they saw.
#[test]
fn a_stray_tap_waits_for_its_line_and_a_fresh_suggestion_replaces_an_untouched_one() {
    let mut stream = telling();
    stream.sent(&land(7), false, 10);
    assert_eq!(stream.batch(), None, "not before its line");
    stream.told(&[(4, By::Seat)], 20);
    let (from, lines) = stream.batch().expect("the stray line");
    assert_eq!(from, 0);
    assert!(
        matches!(&lines[0], Line::Stray(s) if s.n == Some(4) && s.step.source == wire_id(id(7)))
    );

    stream.shown(opening(Route::TapFirst, vec![tap(1)]), 100);
    stream.shown(opening(Route::TapFirst, vec![tap(2)]), 120);
    let open = &stream.open.as_ref().unwrap().payment;
    assert_eq!(open.suggestion[0].source, wire_id(id(2)));
    assert_eq!(open.events.len(), 2);
    stream.edited(
        Happened::Strike {
            source: wire_id(id(2)),
        },
        130,
    );
    stream.shown(opening(Route::TapFirst, vec![tap(3)]), 140);
    assert_eq!(
        stream.open.as_ref().unwrap().payment.suggestion[0].source,
        wire_id(id(2)),
        "once touched, the suggestion stands"
    );
}

/// The gateway's count decides where the lines go on: a batch it kept is
/// dropped here; when it holds another writer's lines too (the table
/// started again mid-game), what waits is numbered on from there and sent
/// again, so nothing is lost and nothing is written twice. A line the
/// contract refuses can be dropped alone.
#[test]
fn the_gateways_count_decides_where_the_stream_goes_on() {
    let mut stream = telling();
    for k in 0..4 {
        stream.shown(opening(Route::TapFirst, vec![tap(1)]), k * 100);
        stream.sent(&PlayerAction::CancelCast, false, k * 100 + 10);
    }
    stream.drop_line(3);
    let (from, lines) = stream.batch().unwrap();
    assert_eq!((from, lines.len()), (0, 3));
    stream.answered(0, 3, 9);
    let (from, lines) = stream.batch().unwrap();
    assert_eq!(
        (from, lines.len()),
        (9, 3),
        "renumbered after another writer's nine"
    );
    stream.answered(9, 3, 12);
    assert_eq!(stream.batch(), None);
}

/// A suggestion for another payment ends the one before as called off when
/// nothing of it was paid; the window its cast-first cast opened is the
/// same payment going on.
#[test]
fn another_payments_suggestion_ends_the_one_before_but_its_window_does_not() {
    let mut stream = telling();
    stream.shown(opening(Route::TapFirst, vec![tap(1)]), 0);
    let mut other = opening(Route::TapFirst, vec![tap(2)]);
    other.object = Some(id(91));
    other.paying.object = Some(wire_id(id(91)));
    stream.shown(other, 10);
    let [called_off] = payments(&stream).try_into().expect("the first is over");
    assert_eq!(called_off.result, Outcome::Cancelled);

    let mut payable = opening(Route::TapFirst, vec![tap(1)]);
    payable.offered = mana::Offered::Payable;
    payable.object = Some(id(92));
    stream.shown(payable, 20);
    stream.pay(&[], 30);
    stream.sent(&PlayerAction::CastSpell { card: id(92) }, false, 40);
    stream.told(&[(4, By::Seat)], 50);
    let mut window = opening(Route::Window, vec![tap(3)]);
    window.object = Some(id(93));
    stream.shown(window, 60);
    let open = &stream.open.as_ref().unwrap().payment;
    assert_eq!(open.route, Route::CastFirst);
    assert_eq!(
        open.suggestion[0].source,
        wire_id(id(1)),
        "the one the player said Pay on, not the window's own"
    );
    assert_eq!(
        open.events
            .iter()
            .filter(|e| e.what == Happened::Shown)
            .count(),
        1
    );
    stream.left(70);
    assert!(stream.paying(), "a paid-for draft that leaves goes on");
}

/// A cast-first payment says Pay once and shows its suggestion once: the
/// window its cast opens, shown again with every view of it, and the draft
/// paying that window are the same Pay going through (the first hosted
/// game logged three `shown` and a second `pay` the player never made).
#[test]
fn a_cast_first_window_shown_again_and_paid_by_the_draft_adds_no_events() {
    let mut stream = telling();
    let mut payable = opening(Route::TapFirst, vec![tap(1), tap(2)]);
    payable.offered = mana::Offered::Payable;
    stream.shown(payable, 0);
    stream.pay(&[], 80);
    stream.sent(&cast(), false, 140);
    stream.told(&[(4, By::Seat)], 170);
    // The window's own plan, as its views come in: changed, then back.
    for (at, plan) in [
        (175, vec![tap(2), tap(1)]),
        (178, vec![tap(1), tap(2)]),
        (181, vec![tap(1)]),
    ] {
        stream.shown(opening(Route::Window, plan), at);
    }
    stream.pay(&[], 185);
    let window = PlayerAction::PayWindow {
        steps: vec![
            PaymentStep::ActivateManaAbility { source: id(1) },
            PaymentStep::ActivateManaAbility { source: id(2) },
        ],
    };
    stream.sent(&window, false, 186);
    stream.told(&[(5, By::Seat)], 260);
    let [payment] = payments(&stream).try_into().expect("one payment");
    let count = |what: Happened| payment.events.iter().filter(|e| e.what == what).count();
    assert_eq!(count(Happened::Shown), 1, "{:?}", payment.events);
    assert_eq!(count(Happened::Pay), 1, "{:?}", payment.events);
    assert_eq!(payment.times.pay, Some(80), "the player's own Pay");
    assert_eq!(
        payment
            .suggestion
            .iter()
            .map(|s| s.source)
            .collect::<Vec<_>>(),
        [wire_id(id(1)), wire_id(id(2))],
        "the suggestion paid on"
    );
    assert_eq!(payment.result, Outcome::TakenWhole);
    assert_eq!(payment.paid_n, Some([4, 5]));
}

/// Mana an effect lets the player add, staged in the draft, is the
/// player's change: the payment is not the suggestion taken whole.
#[test]
fn granted_mana_staged_in_the_draft_is_a_change() {
    let mut stream = telling();
    stream.shown(opening(Route::TapFirst, vec![tap(1)]), 0);
    stream.edited(
        Happened::Granted {
            color: mana::Color::R,
            amount: 1,
        },
        50,
    );
    stream.pay(&[], 80);
    stream.sent(&land(1), false, 90);
    stream.told(&[(4, By::Seat)], 100);
    stream.sent(&cast(), false, 110);
    stream.told(&[(5, By::Seat)], 120);
    let [payment] = payments(&stream).try_into().expect("one payment");
    assert_eq!(payment.result, Outcome::TakenChanged);
    assert_eq!(payment.times.first_touch, Some(50));
    assert!(
        payment
            .events
            .iter()
            .any(|e| matches!(e.what, Happened::Granted { amount: 1, .. }))
    );
}
