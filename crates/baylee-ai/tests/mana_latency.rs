//! Latency guard of the client's path (`MANA-CLIENT-TESTPLAN.md` K): one
//! assessment and one whole decision, on the scenes of the engine tests.
//! A regression watch with a clock, so `#[ignore]`d; run it in release on a
//! quiet machine (`cargo test --release -p baylee-ai --test mana_latency --
//! --ignored --nocapture`). `MANA_LATENCY_SCALE=2` doubles the limits.
//!
//! The plan measures on 200 recorded games with the census CLI
//! (`runtime_path_timing`, `runtime_decision_timing`, limits 100 / 300 us);
//! these are the same limits on the scenes, whose boards are the larger part
//! of the census's.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use std::time::Instant;

use baylee_ai::mana::{Engine, Payment};

fn spread(ns: &mut [u64]) -> (u64, u64) {
    ns.sort_unstable();
    (ns[ns.len() / 2], ns[ns.len() * 99 / 100])
}

#[test]
#[ignore = "a clock: run in release on a quiet machine (see the file's head)"]
fn latency_budget() {
    let scale: u64 = std::env::var("MANA_LATENCY_SCALE")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(1);
    let scene = common::s1();
    let card = scene.card("Elvish Visionary");
    let cost = scene.price(card);
    let question = scene.question(card, &cost);
    let plan = scene.plan(card).expect("a plan");
    let mut engine = Engine::embedded();
    let (mut assess, mut decide) = (Vec::new(), Vec::new());
    for round in 0..2_000 {
        let started = Instant::now();
        engine.assess(&question, &plan).expect("assessed");
        let assessed = started.elapsed();
        let started = Instant::now();
        let again = scene.plan(card);
        let played = engine.decide(Payment::Net, &question, again, &mut |admit| {
            scene.replan(card, admit)
        });
        let decided = started.elapsed();
        std::hint::black_box(played);
        // The ledger would grow with every disagreement.
        let _ = engine.ledger().take_samples(usize::MAX, usize::MAX);
        if round >= 200 {
            assess.push(u64::try_from(assessed.as_nanos()).unwrap_or(u64::MAX));
            decide.push(u64::try_from(decided.as_nanos()).unwrap_or(u64::MAX));
        }
    }
    let (a50, a99) = spread(&mut assess);
    let (d50, d99) = spread(&mut decide);
    eprintln!(
        "assess p50 {a50} ns p99 {a99} ns | decide (with the planner) p50 {d50} ns p99 {d99} ns"
    );
    assert!(a50 <= 100_000 * scale && a99 <= 300_000 * scale, "assess");
    assert!(d50 <= 100_000 * scale && d99 <= 300_000 * scale, "decide");
    // The budget of a frame: a decision of the main thread stays under 2 ms.
    assert!(d99 <= 2_000_000 * scale, "the frame budget");
}
