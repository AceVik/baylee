//! The Mana-AI's bench and model tool. No dependencies, so the same program
//! builds for a desktop, for a phone and for `wasm32-wasip1` (under a WASI
//! runtime), and its numbers are comparable between them.
//!
//! ```text
//! mana_bench sum <model.bmn>            the checksum sidecar's text
//! mana_bench kernels                    the kernels this build and machine run
//! mana_bench net <rows.bin> [options]   the net alone, per row of a shard
//! mana_bench options [options]          static payability, reference and fast
//!
//! options:  --model <model.bmn>   another model than the one built in
//!           --kernel <name>       one kernel (default: every one that runs here)
//!           --passes <n>          passes over the rows (default 20)
//!           --check               also assert every kernel equals the definition
//! ```
//!
//! `net` reports, per kernel, the time of one row (tokens, rounds, every
//! candidate, the pick) as p50, p99 and the mean, in nanoseconds, after one
//! warm-up pass. `options` reports one `outcome` of a candidate on generated
//! land boards.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::type_complexity,
    clippy::needless_pass_by_value,
    reason = "A bench: times in nanoseconds, small counts, arguments as the command line gives them"
)]

use std::time::Instant;

use baylee_mana_net::fast::kernel::{Kernel, Kind};
use baylee_mana_net::fast::{Row, Scratch};
use baylee_mana_net::model::{self, Model};
use baylee_mana_net::net2::Net;
use baylee_mana_net::options::{Class, Convert, Demand, Prepared, Way};
use baylee_mana_net::options_fast::Fast;
use baylee_mana_net::shape2::ROW_BYTES;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| {
        args.iter()
            .position(|arg| arg == name)
            .and_then(|at| args.get(at + 1))
            .cloned()
    };
    let result = match args.first().map(String::as_str) {
        Some("sum") => sum(args.get(1)),
        Some("kernels") => {
            for kernel in Kernel::available() {
                println!("{}", kernel.kind().name());
            }
            println!("best: {}", Kernel::best().kind().name());
            Ok(())
        }
        Some("net") => net(
            args.get(1),
            flag("--model"),
            flag("--kernel"),
            flag("--passes").and_then(|n| n.parse().ok()).unwrap_or(20),
            args.iter().any(|arg| arg == "--check"),
        ),
        Some("options") => {
            options(flag("--passes").and_then(|n| n.parse().ok()).unwrap_or(20));
            Ok(())
        }
        _ => Err("usage: mana_bench sum|kernels|net|options (see the source's head)".to_owned()),
    };
    if let Err(why) = result {
        eprintln!("mana_bench: {why}");
        std::process::exit(2);
    }
}

fn sum(path: Option<&String>) -> Result<(), String> {
    let path = path.ok_or("sum: which file?")?;
    let bytes = std::fs::read(path).map_err(|why| format!("{path}: {why}"))?;
    Model::unverified(&bytes).map_err(|why| format!("{path}: {why}"))?;
    print!("{}", model::sum_text(&bytes));
    Ok(())
}

/// p50, p99 and the mean of `ns`, which it sorts.
fn spread(ns: &mut [u64]) -> (u64, u64, u64) {
    ns.sort_unstable();
    let at = |q: usize| ns[(ns.len() * q / 100).min(ns.len() - 1)];
    let mean = ns.iter().sum::<u64>() / ns.len() as u64;
    (at(50), at(99), mean)
}

fn net(
    rows: Option<&String>,
    model_path: Option<String>,
    only: Option<String>,
    passes: usize,
    check: bool,
) -> Result<(), String> {
    let path = rows.ok_or("net: which rows file?")?;
    let bytes = std::fs::read(path).map_err(|why| format!("{path}: {why}"))?;
    let model = match model_path {
        Some(path) => {
            let bytes = std::fs::read(&path).map_err(|why| format!("{path}: {why}"))?;
            Model::unverified(&bytes).map_err(|why| format!("{path}: {why}"))?
        }
        None => Model::fallback_v2().map_err(|why| why.to_string())?,
    };
    let rows: Vec<Row> = bytes
        .as_chunks::<ROW_BYTES>()
        .0
        .iter()
        .filter_map(|row| Row::read(row))
        .collect();
    if rows.is_empty() {
        return Err(format!("{path}: no rows of {ROW_BYTES} bytes"));
    }
    let candidates: usize = rows
        .iter()
        .map(|row| row.situation().candidates.len())
        .sum();
    println!(
        "model {} | {} rows, {:.1} candidates a row | {} passes",
        model.id(),
        rows.len(),
        candidates as f64 / rows.len() as f64,
        passes
    );
    let (packed, reference) = model
        .packed()
        .zip(model.reference())
        .ok_or("net: this bench reads v2 rows: its model must be a BMN2 file")?;
    let mut scratch = Scratch::new(packed.width());
    // The definition, for the comparison every faster line is read against.
    let mut ns = Vec::with_capacity(rows.len() * passes);
    let mut picks = 0_usize;
    for pass in 0..=passes.min(3) {
        for row in &rows {
            let started = Instant::now();
            let scores = reference.scores(&row.situation());
            picks += Net::pick(&scores).unwrap_or(0);
            if pass > 0 {
                ns.push(started.elapsed().as_nanos() as u64);
            }
        }
    }
    let (p50, p99, mean) = spread(&mut ns);
    println!(
        "{:<18} p50 {p50:>7} ns  p99 {p99:>7} ns  mean {mean:>7} ns",
        "definition"
    );
    for kernel in Kernel::available() {
        if only
            .as_deref()
            .is_some_and(|name| name != kernel.kind().name())
        {
            continue;
        }
        let mut ns = Vec::with_capacity(rows.len() * passes);
        for pass in 0..=passes {
            for row in &rows {
                let started = Instant::now();
                let scores = packed.scores(kernel, &row.situation(), &mut scratch);
                picks += Net::pick(scores).unwrap_or(0);
                if pass > 0 {
                    ns.push(started.elapsed().as_nanos() as u64);
                }
            }
        }
        let (p50, p99, mean) = spread(&mut ns);
        println!(
            "{:<18} p50 {p50:>7} ns  p99 {p99:>7} ns  mean {mean:>7} ns",
            kernel.kind().name()
        );
        if check {
            for (at, row) in rows.iter().enumerate() {
                let want = reference.scores(&row.situation());
                let got = packed.scores(kernel, &row.situation(), &mut scratch);
                if got != &want[..] {
                    return Err(format!(
                        "row {at}: kernel {} differs from the definition",
                        kernel.kind().name()
                    ));
                }
            }
            println!("{:<18} equals the definition on {} rows", "", rows.len());
        }
    }
    std::hint::black_box(picks);
    if only.as_deref().is_some_and(|name| {
        !Kind::ALL
            .iter()
            .any(|kind| kind.name() == name && Kernel::get(*kind).is_some())
    }) {
        return Err("that kernel does not run here (mana_bench kernels)".to_owned());
    }
    Ok(())
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// A land board as a Commander seat has it mid-game: basics, duals, a pain
/// land with its two ways, sometimes a Signet; and what the hand asks.
fn board(rng: &mut Rng) -> (Vec<Class>, Vec<Demand>) {
    let mut classes = Vec::new();
    for _ in 0..3 + rng.below(5) {
        let first = 1_u8 << rng.below(5);
        let colors = if rng.below(3) == 0 {
            first | 1 << rng.below(5)
        } else {
            first
        };
        classes.push(Class::new(1 + rng.below(3) as u16, colors, 1));
    }
    if rng.below(2) == 0 {
        let mut pain = Class::new(1, 0b10_0011, 1);
        pain.ways = vec![
            Way {
                colors: 0b10_0000,
                amount: 1,
                ..Way::default()
            },
            Way {
                colors: 0b00_0011,
                amount: 1,
                life: -1,
                priced: true,
                ..Way::default()
            },
        ];
        classes.push(pain);
    }
    if rng.below(3) == 0 {
        let mut signet = Class::new(1, 0, 0);
        signet.convert = Some(Convert {
            colors: 1 << rng.below(5),
            amount: 1,
            also: vec![(1 << rng.below(5), 1)],
            consumes: 1,
            consumes_colors: 63,
        });
        classes.push(signet);
    }
    let mut demands = Vec::new();
    for _ in 0..4 + rng.below(8) {
        let mut demand = Demand::generic(rng.below(4) as u32);
        for _ in 0..rng.below(3) {
            demand = demand.pip(1 << rng.below(5), 1);
        }
        demands.push(demand);
    }
    (classes, demands)
}

fn options(passes: usize) {
    let mut rng = Rng(0x6d61_6e61_6265_6e63);
    let boards: Vec<(Vec<Class>, Vec<Demand>, Vec<Vec<u16>>)> = (0..500)
        .map(|_| {
            let (classes, demands) = board(&mut rng);
            let used = (0..6)
                .map(|_| {
                    classes
                        .iter()
                        .map(|class| rng.below(u64::from(class.left) + 1) as u16)
                        .collect()
                })
                .collect();
            (classes, demands, used)
        })
        .collect();
    let payer = |demands: &[Demand]| Some(demands.len() - 1);
    let mut fast = Fast::new();
    let (mut reference_ns, mut fast_ns, mut prepare_ns) = (Vec::new(), Vec::new(), Vec::new());
    let mut differing = 0_usize;
    for pass in 0..=passes {
        for (classes, demands, used) in &boards {
            let started = Instant::now();
            let prepared = Prepared::with_life(classes, demands, 20);
            let prepared = payer(demands).map_or(prepared.clone(), |d| prepared.paying(d));
            let made = started.elapsed().as_nanos() as u64;
            let started = Instant::now();
            let fits = fast
                .prepare(classes, demands, 20, false, payer(demands))
                .is_ok();
            if pass > 0 {
                prepare_ns.push((made, started.elapsed().as_nanos() as u64));
            }
            for used in used {
                let started = Instant::now();
                let want = prepared.outcome_priced(used, None);
                let slow = started.elapsed().as_nanos() as u64;
                if !fits {
                    continue;
                }
                let started = Instant::now();
                let got = fast.outcome(used, None);
                let quick = started.elapsed().as_nanos() as u64;
                differing += usize::from(got != want);
                if pass > 0 {
                    reference_ns.push(slow);
                    fast_ns.push(quick);
                }
            }
        }
    }
    let (p50, p99, mean) = spread(&mut reference_ns);
    println!("outcome reference  p50 {p50:>7} ns  p99 {p99:>7} ns  mean {mean:>7} ns");
    let (p50, p99, mean) = spread(&mut fast_ns);
    println!("outcome fast       p50 {p50:>7} ns  p99 {p99:>7} ns  mean {mean:>7} ns");
    let mut made: Vec<u64> = prepare_ns.iter().map(|pair| pair.0).collect();
    let (p50, p99, _) = spread(&mut made);
    println!("prepare reference  p50 {p50:>7} ns  p99 {p99:>7} ns");
    let mut made: Vec<u64> = prepare_ns.iter().map(|pair| pair.1).collect();
    let (p50, p99, _) = spread(&mut made);
    println!("prepare fast       p50 {p50:>7} ns  p99 {p99:>7} ns");
    println!("outcomes that differ from the reference: {differing}");
}
