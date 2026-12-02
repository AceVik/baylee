//! Pool sweep execution, reporting and bounds checking for mana population tests.

use super::super::{Tally, walk_face};
use baylee_cards_dsl::CardDef;
use std::ops::RangeInclusive;

/// Which faces of a card one sweep walks.
pub(super) type Faces = fn(&CardDef) -> Vec<usize>;

pub(super) fn walk(slice: &[&'static CardDef], faces: Faces) -> (Vec<String>, Tally) {
    let mut offenders = Vec::new();
    let mut tally = Tally::default();
    for def in slice {
        for index in faces(def) {
            walk_face(def, index, &mut offenders, &mut tally);
        }
    }
    (offenders, tally)
}

pub(super) fn sweep(faces: Faces) -> (Vec<String>, Tally) {
    let cards: Vec<&'static CardDef> = baylee_cards::all()
        .filter(|d| !faces(d).is_empty())
        .collect();
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    let chunk = cards.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = cards
            .chunks(chunk)
            .map(|slice| crate::engine::testkit::spawn_named(scope, move || walk(slice, faces)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("mana sweep chunk"))
            .fold(
                (Vec::new(), Tally::default()),
                |(mut all, mut total), (found, one)| {
                    all.extend(found);
                    total.absorb(&one);
                    (all, total)
                },
            )
    })
}

/// How small each arm of one sweep may get before it has stopped measuring,
/// and, for what the text reader counts, how large.
///
/// The text reader's buckets are bounded on both sides, because a misread
/// marker moves lines from one bucket to another and a floor alone passes
/// that. The bounds will move with the pool; a trip is the moment to measure
/// again, not to widen.
pub(super) struct Bounds {
    pub(super) colors: usize,
    pub(super) routes: usize,
    pub(super) promises: RangeInclusive<usize>,
    pub(super) opponents_lands: RangeInclusive<usize>,
    pub(super) creature_promises: RangeInclusive<usize>,
    pub(super) fully_read: usize,
    pub(super) arrived_tapped: usize,
    pub(super) costly_lines: RangeInclusive<usize>,
    pub(super) triggered_lines: RangeInclusive<usize>,
    pub(super) granted_lines: RangeInclusive<usize>,
    pub(super) unparsed: RangeInclusive<usize>,
    pub(super) self_granted: RangeInclusive<usize>,
    pub(super) busy: usize,
    pub(super) not_implemented: usize,
}

/// Runs one sweep, prints what it counted, and holds it to `bounds`.
pub(super) fn hold(what: &str, faces: Faces, bounds: &Bounds) {
    let (offenders, tally) = sweep(faces);
    report(what, &tally);
    assert!(
        offenders.is_empty(),
        "{what}: {} disagreements between a card, its printed text and the engine: \
         {offenders:#?}",
        offenders.len()
    );
    check(what, &tally, bounds);
}

/// What one sweep counted, printed.
pub(super) fn report(what: &str, tally: &Tally) {
    println!(
        "{what}: {} printed promises made ({} of them the opponent's lands', {} by creatures \
         that were not summoning sick, of {} such creatures), {} faces read whole, {} arrived \
         tapped and were untapped; {} faces of cards not implemented; printed mana lines: {} \
         costing more than the tap, {} triggered, {} granted to other objects, {} unparsed:\n{}",
        tally.promises + tally.opponents_lands,
        tally.opponents_lands,
        tally.creature_promises,
        tally.creatures,
        tally.fully_read,
        tally.entered_tapped,
        tally.not_implemented,
        tally.costly_lines,
        tally.triggered_lines,
        tally.granted_lines,
        tally.unparsed.len(),
        tally.unparsed.join("\n"),
    );
    println!(
        "{what}: {} colours proven over {} routes. Skipped: {} abilities behind a board \
         condition, {} that cost more than the tap, {} `simple_mana` will not read, {} faces \
         printing two basic land types, {} that give themselves one, {} offered the mana \
         their own grant gives them, {} still answering their own arrival or gone",
        tally.colors,
        tally.routes,
        tally.conditional,
        tally.costly,
        tally.unreadable,
        tally.dual_typed,
        tally.self_typed,
        tally.self_granted,
        tally.busy
    );
}

/// Holds one sweep's counts to its bounds.
pub(super) fn check(what: &str, tally: &Tally, bounds: &Bounds) {
    let floors = [
        ("colours proven", tally.colors, bounds.colors),
        ("routes checked", tally.routes, bounds.routes),
        ("faces read whole", tally.fully_read, bounds.fully_read),
        (
            "faces that arrived tapped",
            tally.entered_tapped,
            bounds.arrived_tapped,
        ),
    ];
    for (arm, got, floor) in floors {
        assert!(
            got >= floor,
            "{what}: {got} {arm}, under the floor of {floor}"
        );
    }
    let ranges = [
        (
            "printed promises made, the opponent's lands' aside",
            tally.promises,
            &bounds.promises,
        ),
        (
            "promises of the opponent's lands made",
            tally.opponents_lands,
            &bounds.opponents_lands,
        ),
        (
            "promises made by creatures",
            tally.creature_promises,
            &bounds.creature_promises,
        ),
        (
            "mana lines costing more than the tap",
            tally.costly_lines,
            &bounds.costly_lines,
        ),
        (
            "triggered mana lines",
            tally.triggered_lines,
            &bounds.triggered_lines,
        ),
        (
            "mana lines granted to other objects",
            tally.granted_lines,
            &bounds.granted_lines,
        ),
        (
            "mana lines not parsed",
            tally.unparsed.len(),
            &bounds.unparsed,
        ),
        (
            "faces offered their own grant",
            tally.self_granted,
            &bounds.self_granted,
        ),
    ];
    for (arm, got, range) in ranges {
        assert!(
            range.contains(&got),
            "{what}: {got} {arm}, outside {range:?}"
        );
    }
    assert!(
        tally.busy <= bounds.busy,
        "{what}: {} faces could not be judged on their board, over the ceiling of {}",
        tally.busy,
        bounds.busy
    );
    assert!(
        tally.not_implemented <= bounds.not_implemented,
        "{what}: {} faces had their printed mana counted rather than judged, over the \
         ceiling of {}",
        tally.not_implemented,
        bounds.not_implemented
    );
}
