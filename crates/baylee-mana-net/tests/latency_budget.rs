//! Latency guard of the net (`MANA-CLIENT-TESTPLAN.md` K): one situation
//! scored, per kernel, over the 1,000 fixture rows, 20 passes. A regression
//! watch, not a unit test: a clock in `cargo test` is flaky, so it is
//! `#[ignore]`d and runs in the gate on a quiet machine, in release:
//!
//! ```text
//! cargo test --release -p baylee-mana-net --test latency_budget -- --ignored --nocapture
//! ```
//!
//! The limits are the plan's (the 12.12.2026 measurement is a third of each).
//! `MANA_LATENCY_SCALE=2` doubles them for a loaded or slower machine; the
//! quantiles are of the per-row time.
mod common;

use std::time::Instant;

use baylee_mana_net::fast::kernel::{Kernel, Kind};
use baylee_mana_net::fast::{PackedNet, Row, Scratch};
use baylee_mana_net::net2::Net;
use baylee_mana_net::shape2::ROW_BYTES;

/// `(p50, p99)` limits in nanoseconds of the plan's table K, or none for a
/// kernel the plan sets no limit for.
const fn limits(kind: Kind) -> Option<(u64, u64)> {
    match kind {
        Kind::Scalar => Some(if cfg!(target_family = "wasm") {
            (200_000, 500_000)
        } else {
            (60_000, 150_000)
        }),
        Kind::Avx2 => Some((6_000, 20_000)),
        Kind::Avx512Vnni => Some((5_000, 15_000)),
        Kind::Simd128 => Some((25_000, 80_000)),
        Kind::RelaxedSimd => Some((20_000, 60_000)),
        // The ARM kernels run under an emulator or on a device nobody measured.
        Kind::Neon | Kind::NeonDot => None,
    }
}

#[test]
#[ignore = "a clock: run in release on a quiet machine (see the file's head)"]
fn the_net_stays_within_the_plans_latency() {
    let scale: u64 = std::env::var("MANA_LATENCY_SCALE")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(1);
    let packed = PackedNet::from_bytes(common::NET).expect("the fixture's net");
    let rows: Vec<Row> = common::ROWS
        .as_chunks::<ROW_BYTES>()
        .0
        .iter()
        .map(|bytes| Row::read(bytes).expect("a row"))
        .collect();
    let mut scratch = Scratch::new(packed.width());
    let mut failures = Vec::new();
    for kernel in Kernel::available() {
        let name = kernel.kind().name();
        let mut ns = Vec::with_capacity(rows.len() * 20);
        let mut picks = 0_usize;
        for pass in 0..=20 {
            for row in &rows {
                let started = Instant::now();
                let scores = packed.scores(kernel, &row.situation(), &mut scratch);
                picks += Net::pick(scores).unwrap_or(0);
                if pass > 0 {
                    ns.push(u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX));
                }
            }
        }
        std::hint::black_box(picks);
        ns.sort_unstable();
        let (p50, p99) = (ns[ns.len() / 2], ns[ns.len() * 99 / 100]);
        eprintln!("{name:<18} p50 {p50:>7} ns  p99 {p99:>7} ns");
        if let Some((max50, max99)) = limits(kernel.kind()) {
            if p50 > max50 * scale || p99 > max99 * scale {
                failures.push(format!(
                    "{name}: p50 {p50} ns (limit {}), p99 {p99} ns (limit {})",
                    max50 * scale,
                    max99 * scale
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
