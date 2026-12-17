//! An assessment reuses its buffers (`MANA-CLIENT-TESTPLAN.md` E3): asked
//! the same question again and again, the engine allocates as much each
//! time, never more than the first, and no more than it did when this was
//! written. The view adapter (sources, classes, `Parts`) still allocates, 126 times;
//! the net and `options_fast` do not (E1, E2). One test in this file, so no
//! other test thread allocates while it counts.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use baylee_ai::mana::Engine;

/// Counts every allocation and reallocation of the process.
struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is handed to `System` unchanged; only a counter is added.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// Allocations of one assessment of S1's spell: 165 when this test was written
/// (12.12.2026), 126 after the card prices are read once and a board without
/// a restricted mana ability skips reading every offer a second time
/// (13.12.2026); the bound is that and ten percent. What is left is the
/// readers `seat_mana_sources` (the planner's `Source`s, each with its own
/// `Vec`s), `classes_of` (its string keys) and the price of a spell
/// (`spell_price`), which the house shares.
const MEASURED: usize = 126;
/// The same question put to the shipped v3 net: the second static input (the
/// pay bits after the resolution) and the amounts after, 139 measured.
const MEASURED_V3: usize = 139;

/// E3: the same question a hundred times: as many allocations each time
/// from the second on, no more than the first, and within the bound.
#[test]
fn an_assessment_reuses_its_buffers() {
    // The v2 fallback, and the shipped v3 net (which reads a second static
    // input, the one after the resolution).
    reuses(
        Engine::with(baylee_ai::mana::model::Model::fallback_v2()),
        MEASURED,
    );
    reuses(Engine::embedded(), MEASURED_V3);
}

fn reuses(mut engine: Engine, measured: usize) {
    let scene = common::s1();
    let card = scene.card("Elvish Visionary");
    let plan = scene.plan(card).expect("a plan");
    let cost = scene.price(card);
    let question = scene.question(card, &cost);
    let mut counts = Vec::with_capacity(100);
    for _ in 0..100 {
        let before = ALLOCATIONS.load(Ordering::SeqCst);
        let assessed = engine.assess(&question, &plan);
        let after = ALLOCATIONS.load(Ordering::SeqCst);
        assert_eq!(assessed, Ok(()));
        counts.push(after - before);
    }
    eprintln!(
        "allocations per assessment: first {}, then {}",
        counts[0], counts[1]
    );
    assert!(
        counts[1..].iter().all(|&count| count == counts[1]),
        "the same from the second call on: {counts:?}"
    );
    assert!(counts[1] <= counts[0], "{counts:?}");
    let bound = measured + measured / 10;
    assert!(
        counts[1] <= bound,
        "{} allocations an assessment, the bound is {bound} ({measured} measured and 10 %)",
        counts[1]
    );
}
