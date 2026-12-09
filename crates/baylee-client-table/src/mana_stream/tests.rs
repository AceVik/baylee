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

fn opening(route: Route, suggestion: Vec<manaplan::Step>) -> Opening {
    Opening {
        paying: mana::Paying {
            what: Paid::Spell,
            object: Some(wire_id(id(90))),
            card: Some(mana::Card {
                index: 9123,
                face: 0,
            }),
            mode: None,
            ability: None,
        },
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

/// A stream the engine has told a line, as at any recorded table.
fn telling() -> ManaStream {
    let mut stream = ManaStream::default();
    stream.told(&[(3, By::Seat)], 0);
    stream
}

fn payments(stream: &ManaStream) -> Vec<mana::Payment> {
    stream
        .batch()
        .map(|(_, lines)| lines)
        .unwrap_or_default()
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
    stream.sent_tap(&tap(1), false, 20);
    stream.sent_closing(Sent::Cast, &[], 30);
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
    stream.pay(1_400);
    stream.sent_tap(&tap(1), false, 1_450);
    stream.told(&[(4, By::Seat)], 1_500);
    stream.sent_tap(&tap(2), false, 1_550);
    stream.told(&[(5, By::Seat)], 1_600);
    stream.sent_closing(Sent::Cast, &[], 1_650);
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
    payment.events.iter().for_each(|e| assert!(e.dt <= 700));
}

/// The player struck a source and chose another: the suggestion was taken
/// and changed, the struck source and the hand's tap say how.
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
    stream.pay(800);
    stream.sent_tap(&tap(1), false, 810);
    stream.told(&[(4, By::Seat)], 820);
    stream.sent_tap(&tap(5), true, 830);
    stream.told(&[(5, By::Seat)], 840);
    stream.sent_closing(Sent::Cast, &[], 850);
    stream.told(&[(6, By::Seat)], 860);
    let [payment] = payments(&stream).try_into().expect("one payment");
    assert_eq!(payment.result, Outcome::TakenChanged);
    assert_eq!(payment.struck, [wire_id(id(2))]);
    assert_eq!(payment.taps[1].how, How::Hand);
    assert_eq!(payment.times.first_touch, Some(300));
    let colored = manaplan::Step {
        color: Some(ManaColor::Green),
        ..tap(1)
    };
    let mut edited = telling();
    edited.shown(opening(Route::TapFirst, vec![tap(1)]), 0);
    edited.sent_tap(&colored, false, 10);
    assert_eq!(
        edited.open.as_ref().unwrap().payment.taps[0].how,
        How::PlanEdited,
        "the suggestion's source with another colour"
    );
}

/// A window's taps go as one `PayWindow`: every tap carries its line, the
/// cast before it opens the payment's lines, and a refused window keeps the
/// payment open for the same taps to go again.
#[test]
fn a_window_paid_after_its_cast_carries_both_lines_and_survives_a_refusal() {
    let mut stream = telling();
    stream.shown(opening(Route::CastFirst, vec![tap(1), tap(2)]), 0);
    stream.sent_cast_first(100);
    stream.told(&[(4, By::Seat)], 150);
    stream.pay(400);
    stream.sent_closing(Sent::PayWindow, &[(tap(1), false), (tap(2), false)], 410);
    stream.refused(450);
    assert!(stream.paying(), "the window comes back with the draft");
    assert!(stream.open.as_ref().unwrap().payment.taps.is_empty());
    stream.sent_closing(Sent::PayWindow, &[(tap(1), false), (tap(2), false)], 500);
    stream.told(&[(5, By::Seat)], 550);
    let [payment] = payments(&stream).try_into().expect("one payment");
    assert_eq!(payment.paid_n, Some([4, 5]));
    assert!(payment.taps.iter().all(|t| t.n == Some(5)));
    assert_eq!(payment.result, Outcome::TakenWhole);
    assert!(payment.events.iter().any(|e| e.what == Happened::Refused));
}

/// A cast taken back ends its payment as called off; the clock answering
/// for the seat moves no tap's line.
#[test]
fn a_cast_taken_back_is_cancelled_and_the_clock_is_not_the_player() {
    let mut stream = telling();
    stream.shown(opening(Route::TapFirst, vec![tap(1)]), 0);
    stream.sent_tap(&tap(1), false, 10);
    stream.told(&[(4, By::Clock)], 20);
    assert_eq!(stream.open.as_ref().unwrap().payment.taps[0].n, None);
    stream.told(&[(5, By::Seat)], 30);
    stream.cancelled(40);
    let [payment] = payments(&stream).try_into().expect("one payment");
    assert_eq!(payment.result, Outcome::Cancelled);
    assert_eq!(payment.taps[0].n, Some(5));
}

/// A tap for no payment is a stray line, held back until the engine tells
/// its line; a payment's suggestion shown again before the player touched
/// it is the one they saw.
#[test]
fn a_stray_tap_waits_for_its_line_and_a_fresh_suggestion_replaces_an_untouched_one() {
    let mut stream = telling();
    stream.sent_tap(&tap(7), false, 10);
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
/// again, so nothing is lost and nothing is written twice.
#[test]
fn the_gateways_count_decides_where_the_stream_goes_on() {
    let mut stream = telling();
    for k in 0..3 {
        stream.shown(opening(Route::TapFirst, vec![tap(1)]), k * 100);
        stream.cancelled(k * 100 + 10);
    }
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
