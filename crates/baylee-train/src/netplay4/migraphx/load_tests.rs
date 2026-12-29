//! Opt-in load curve for independent callers of the same two G3 sessions.
use crate::encoder_contract::{Encoder, P0, Seat, Table};
use crate::features4::{EncodedCandidates4, HeadKind4, PendingKind4};
use crate::features11::{encode_candidates11, encode_state11};
use crate::netplay4::RECURRENT_SLOTS;
use crate::netplay4::{BatchedNet4, CatalogPolicy4, StepOutputs, StepRow};
use anyhow::{Context as _, ensure};
use baylee_driver::{AcceleratorKind, GraphPrecision, HardwareConfig};
use std::path::Path;
use std::sync::{Barrier, OnceLock};
use std::time::{Duration, Instant};

struct Request {
    row: StepRow,
    choices: usize,
    pairs: usize,
    best: Option<usize>,
}

fn check(
    out: &StepOutputs,
    d: usize,
    choices: usize,
    pairs: usize,
) -> anyhow::Result<Option<usize>> {
    let finite = |xs: &[f32]| xs.iter().all(|v| v.is_finite());
    ensure!(
        out.h_out.len() == RECURRENT_SLOTS * d && finite(&out.h_out),
        "bad memory"
    );
    ensure!(
        out.cand_logits.len() == choices.max(1) && finite(&out.cand_logits[..choices]),
        "bad candidates"
    );
    ensure!(
        out.pair_logits.len() == pairs.max(1) && finite(&out.pair_logits[..pairs]),
        "bad pairs"
    );
    ensure!(
        out.value.is_finite()
            && out.scalar_pred.is_finite()
            && out.confidence.is_some_and(f32::is_finite),
        "bad scalar output"
    );
    if let Some(emb) = &out.embeddings {
        ensure!(
            emb.state.len() == d
                && finite(&emb.state)
                && emb.candidates.len() == choices.max(1) * d
                && finite(&emb.candidates[..choices * d])
                && emb.pairs.len() == pairs.max(1) * d
                && finite(&emb.pairs[..pairs * d]),
            "bad embeddings"
        );
    }
    Ok((0..choices).max_by(|&a, &b| out.cand_logits[a].total_cmp(&out.cand_logits[b])))
}

fn warmup(net: &BatchedNet4) -> anyhow::Result<[Request; 2]> {
    let mut table = Table::new(
        3,
        "Plains",
        [
            Seat {
                hand: &["Plains"],
                battlefield: &["Forest", "Mountain", "Island", "Swamp"],
            },
            Seat {
                hand: &[],
                battlefield: &[],
            },
        ],
    );
    table.reach_main(P0);
    let seen = Encoder::V11.observe(&table.session, P0);
    let observation = encode_state11(&seen, None, None, &[None, None]);
    let empty = EncodedCandidates4 {
        head: HeadKind4::SingleChoice,
        pending_kind: PendingKind4::Priority,
        min_choices: 0,
        max_choices: 0,
        candidates: vec![],
        pairs: vec![],
        pair_objects: vec![],
    };
    let roots = net.model.rule_roots.as_deref();
    let d = net.model.d_model;
    let initial = vec![0.0; RECURRENT_SLOTS * d];
    let k0 = StepRow::pack(&observation, &empty, &initial, 0, 11, roots)?;
    let observed = net.run(k0.clone())?;
    check(&observed, d, 0, 0)?;
    let (pending, view) = Encoder::V11.view_for(&table.session, P0);
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let choices = menu.candidates.len();
    let pairs = menu.pairs.len();
    ensure!(choices > 1, "the load fixture requires a real choice");
    let k11 = StepRow::pack(&state, &menu, &observed.h_out, 11, 11, roots)?;
    let best = check(&net.run(k11.clone())?, d, choices, pairs)?;
    eprintln!("G3 warm K0+K11 choices={choices} argmax={best:?}");
    Ok([
        Request {
            row: k0,
            choices: 0,
            pairs: 0,
            best: None,
        },
        Request {
            row: k11,
            choices,
            pairs,
            best,
        },
    ])
}

// Each client submits its own packed row. Measure from the first dispatch
// to the last reply, excluding thread setup, cloning and output checks.
fn wave(
    net: &BatchedNet4,
    requests: &[Request; 2],
    clients: usize,
    mixed: bool,
    times: &mut Vec<Duration>,
) -> anyhow::Result<Duration> {
    // Let clients exit if the host cannot start every thread. A barrier
    // waiting for an absent participant would otherwise never release.
    let launch = &OnceLock::<Option<Barrier>>::new();
    std::thread::scope(|scope| {
        let mut jobs = Vec::with_capacity(clients);
        for i in 0..clients {
            let request = &requests[if mixed { i % 2 } else { 1 }];
            let row = request.row.clone();
            let job =
                std::thread::Builder::new().spawn_scoped(scope, move || -> anyhow::Result<_> {
                    launch
                        .wait()
                        .as_ref()
                        .context("load wave cancelled")?
                        .wait();
                    let start = Instant::now();
                    let result = net.run(row);
                    let end = Instant::now();
                    let out =
                        result.with_context(|| format!("client {i} K{}", request.row.k_val))?;
                    let best = check(&out, net.model.d_model, request.choices, request.pairs)?;
                    ensure!(
                        best == request.best,
                        "client {i} changed argmax from {:?} to {best:?}",
                        request.best
                    );
                    Ok((start, end))
                });
            jobs.push(job.inspect_err(|_| {
                let _ = launch.set(None);
            })?);
        }
        launch
            .set(Some(Barrier::new(clients)))
            .expect("single launch");
        let mut first = None;
        let mut last = None;
        for job in jobs {
            let (start, end) = job.join().expect("G3 client panicked")?;
            first = Some(first.map_or(start, |previous: Instant| previous.min(start)));
            last = Some(last.map_or(end, |previous: Instant| previous.max(end)));
            times.push(end - start);
        }
        Ok(last.context("empty wave")? - first.context("empty wave")?)
    })
}

#[test]
#[ignore = "requires native AMD MIGraphX and BAYLEE_G3_MIGRAPHX_MODEL"]
fn g3_load_curve() -> anyhow::Result<()> {
    let path = std::env::var_os("BAYLEE_G3_MIGRAPHX_MODEL")
        .context("set BAYLEE_G3_MIGRAPHX_MODEL to the G3 export")?;
    let hw = HardwareConfig {
        accelerator: AcceleratorKind::MiGraphX,
        precision: GraphPrecision::Fp32,
        graceful_cpu_fallback: false,
        ..HardwareConfig::default()
    };
    let net = BatchedNet4::load_migraphx_g3(Path::new(&path), CatalogPolicy4::Exact, &hw, 11)?;
    let requests = warmup(&net)?;
    let deadline = Instant::now() + Duration::from_secs(100);
    let mut reserve = Duration::from_secs(1);
    for (mixed, levels) in [
        (false, &[1, 2, 4, 8, 16, 32][..]),
        (true, &[4, 16, 64][..]),
        (false, &[64, 128][..]),
    ] {
        for &clients in levels {
            let mut times = Vec::new();
            let mut elapsed = Duration::ZERO;
            let mode = if mixed { "K0+K11" } else { "K11" };
            for _ in 0..16_usize.div_ceil(clients).max(2) {
                if Instant::now() + reserve >= deadline {
                    eprintln!(
                        "G3 stopping at load budget before {mode} clients={clients}, completed={}",
                        times.len()
                    );
                    return Ok(());
                }
                let took = wave(&net, &requests, clients, mixed, &mut times)?;
                elapsed += took;
                reserve = (took * 2).max(Duration::from_secs(1));
                times.sort_unstable();
                if times[(times.len() * 95).div_ceil(100) - 1] > Duration::from_secs(4) {
                    break;
                }
            }
            let count = times.len();
            let rate = f64::from(u32::try_from(count)?) / elapsed.as_secs_f64();
            let p95 = times[(count * 95).div_ceil(100) - 1];
            eprintln!(
                "G3 {mode} clients={clients} requests={count} req/s={rate:.2} p50={:?} p95={p95:?} max={:?}",
                times[(count - 1) / 2],
                times[count - 1]
            );
            if p95 > Duration::from_secs(4) {
                eprintln!("G3 stopping at p95 > 4s");
                return Ok(());
            }
        }
    }
    Ok(())
}
