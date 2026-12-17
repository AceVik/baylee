//! Latency guard of the client's path (`MANA-CLIENT-TESTPLAN.md` K): one
//! assessment and one whole decision, on the scenes of the engine tests, for
//! the shipped v3 net and the v2 fallback (and a commander cast, which only
//! the v3 net is asked about). A regression watch with a clock, so
//! `#[ignore]`d; run it in release on a quiet machine
//! (`cargo test --release -p baylee-ai --test mana_latency -- --ignored
//! --nocapture`). `MANA_LATENCY_SCALE=2` doubles the limits.
//!
//! The plan measures on 200 recorded games with the census CLI
//! (`runtime_path_timing`, `runtime_decision_timing`, limits 100 / 300 us);
//! these are the same limits on the scenes, whose boards are the larger part
//! of the census's.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use std::time::Instant;

use baylee_ai::mana::model::Model;
use baylee_ai::mana::{Engine, Payment};
use baylee_client_core::manaplan::Plan;
use baylee_core::ids::ObjectId;
use baylee_core::mana::ManaCost;
use baylee_engine::choice::CastModeKind;
use common::Scene;

/// Plans again for a card with some sources kept back.
type Replan<'a> = &'a dyn Fn(&dyn Fn(ObjectId) -> bool) -> Option<Plan>;

fn spread(ns: &mut [u64]) -> (u64, u64) {
    ns.sort_unstable();
    (ns[ns.len() / 2], ns[ns.len() * 99 / 100])
}

/// Times `engine` on paying for `card` of `scene` at `cost`: `(assess p50,
/// p99, decide p50, p99)` in ns.
fn measure(
    engine: &mut Engine,
    scene: &Scene,
    card: ObjectId,
    cost: &ManaCost,
    plan_of: &dyn Fn() -> Option<Plan>,
    replan: Replan,
) -> (u64, u64, u64, u64) {
    let question = scene.question(card, cost);
    let plan = plan_of().expect("a plan");
    let (mut assess, mut decide) = (Vec::new(), Vec::new());
    for round in 0..2_000 {
        let started = Instant::now();
        engine.assess(&question, &plan).expect("assessed");
        let assessed = started.elapsed();
        let started = Instant::now();
        let played = engine.decide(Payment::Net, &question, plan_of(), &mut |admit| {
            replan(admit)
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
    (a50, a99, d50, d99)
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
    let engines: Vec<(&str, Engine)> = vec![
        ("v3 shipped", Engine::embedded()),
        ("v2 fallback", Engine::with(Model::fallback_v2())),
    ];
    for (name, mut engine) in engines {
        let (a50, a99, d50, d99) = measure(
            &mut engine,
            &scene,
            card,
            &cost,
            &|| scene.plan(card),
            &|admit| scene.replan(card, admit),
        );
        eprintln!(
            "{name}, hand cast: assess p50 {a50} ns p99 {a99} ns | decide (with the planner) p50 {d50} ns p99 {d99} ns"
        );
        assert!(a50 <= 100_000 * scale && a99 <= 300_000 * scale, "assess");
        assert!(d50 <= 100_000 * scale && d99 <= 300_000 * scale, "decide");
        // The budget of a frame: a decision of the main thread stays under 2 ms.
        assert!(d99 <= 2_000_000 * scale, "the frame budget");
    }

    // A commander from the command zone: the v3 net only.
    let scene = common::commander_scene();
    let commander = scene.view.seat(common::ME).expect("seat").commanders[0].object;
    let price = baylee_ai::mana::spell_read(&scene.view, &scene.legal, commander)
        .expect("priced")
        .price;
    let plan_of = || {
        baylee_ai::plan_for_spell(
            &price,
            &scene.pool(),
            &scene.view,
            &scene.legal,
            commander,
            CastModeKind::Normal,
        )
    };
    let replan = |admit: &dyn Fn(ObjectId) -> bool| {
        baylee_ai::plan_for_spell_among(
            &price,
            &scene.pool(),
            &scene.view,
            &scene.legal,
            commander,
            CastModeKind::Normal,
            admit,
        )
    };
    let (a50, a99, d50, d99) = measure(
        &mut Engine::embedded(),
        &scene,
        commander,
        &price,
        &plan_of,
        &replan,
    );
    eprintln!(
        "v3 shipped, command zone: assess p50 {a50} ns p99 {a99} ns | decide p50 {d50} ns p99 {d99} ns"
    );
    assert!(a50 <= 100_000 * scale && a99 <= 300_000 * scale, "assess");
    assert!(d50 <= 100_000 * scale && d99 <= 300_000 * scale, "decide");
}
