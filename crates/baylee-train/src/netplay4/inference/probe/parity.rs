//! Native Core ML against an independent CPU run of the same G3 export.
//! Keep graph sets sequential even when both ignored tests are selected.

use super::{
    BatchedNet4, CARD_DSL_WIDTH, PAIRS, RECURRENT_SLOTS, StepOutputs, StepRow, row, validate,
};
use crate::netplay4::{BatchLimits4, CatalogPolicy4, ModelIdentity};
use anyhow::{Context as _, ensure};
use baylee_driver::selection::Device;
use baylee_driver::{AcceleratorKind, GraphPrecision, HardwareConfig};
use std::{path::Path, sync::Mutex, time::Instant};

static EXPORT: Mutex<()> = Mutex::new(());

// Eight ability slots on each of eight sources, followed by pass. Exactly
// 65 candidates, beyond the small fixed lane, with no change to any other axis.
fn oversized(step: &mut StepRow) {
    step.candidates = 65;
    step.cand_feat = vec![0.0; step.candidates * step.cand_width];
    step.cand_dsl = vec![0.0; step.candidates * CARD_DSL_WIDTH];
    step.cand_rules = vec![0; step.candidates * 2];
    step.cand_mask = vec![true; step.candidates];
    step.cand_entity = vec![-1; step.candidates];
    step.cand_seat = vec![-1; step.candidates];
    for i in 0_u8..64 {
        let start = usize::from(i) * step.cand_width;
        step.cand_feat[start + 4] = 1.0;
        step.cand_feat[start + 17] = f32::from(i % 8) / 8.0;
        step.cand_entity[usize::from(i)] = i64::from(i / 8);
    }
    step.cand_feat[64 * step.cand_width] = 1.0;
}

struct Pair {
    observed: StepOutputs,
    decision: StepOutputs,
    legal: Vec<bool>,
}

fn exercise(
    path: &Path,
    device: Device,
    overflow: bool,
) -> anyhow::Result<(ModelIdentity, Vec<Pair>)> {
    let cpu = device == Device::Cpu;
    let hardware = HardwareConfig {
        accelerator: if cpu {
            AcceleratorKind::Cpu
        } else {
            AcceleratorKind::CoreMl
        },
        device: Some(device),
        precision: GraphPrecision::Fp32,
        graceful_cpu_fallback: !cpu && overflow,
        allow_tf32: false,
        intra_threads: 1,
        ..HardwareConfig::default()
    };
    let started = Instant::now();
    let net = BatchedNet4::load_g3_with_hardware(
        path,
        BatchLimits4::for_rows(1),
        CatalogPolicy4::Exact,
        &hardware,
        1,
        11,
    )?;
    eprintln!("{device:?} K0+K11 open {:?}", started.elapsed());
    ensure!(
        net.driver_config()
            .is_some_and(|hw| hw.accelerator == hardware.accelerator && hw.device == Some(device)),
        "the primary provider fell back during startup"
    );
    ensure!(
        net.model.encoder_version == 11 && net.model.identity.precision.is_none(),
        "requires FP32 E11"
    );
    let width = net.model.d_model;
    let mut pairs = Vec::new();
    for &wide in if overflow {
        &[false, true, false][..]
    } else {
        &[false][..]
    } {
        let observation = row(0, vec![0.0; RECURRENT_SLOTS * width]);
        let started = Instant::now();
        let observed = net.run(observation)?;
        let k0 = started.elapsed();
        validate(&observed, width)?;
        // Feed each provider its own observation so drift propagates to K11.
        let mut step = row(11, observed.h_out.clone());
        if wide {
            oversized(&mut step);
        }
        let legal = step.cand_mask.clone();
        let started = Instant::now();
        let decision = net.run(step)?;
        eprintln!(
            "{device:?} C={} K0={k0:?} K11={:?}",
            legal.len(),
            started.elapsed()
        );
        if wide {
            ensure!(
                decision.cand_logits.len() == legal.len()
                    && decision.pair_logits.len() == PAIRS
                    && decision.h_out.len() == RECURRENT_SLOTS * width
                    && decision
                        .cand_logits
                        .iter()
                        .chain(&decision.pair_logits)
                        .chain(&decision.h_out)
                        .all(|v| v.is_finite())
                    && decision.value.is_finite()
                    && decision.scalar_pred.is_finite()
                    && decision
                        .confidence
                        .is_some_and(|p| (0.0..=1.0).contains(&p)),
                "invalid overflow response"
            );
        } else {
            validate(&decision, width)?;
        }
        pairs.push(Pair {
            observed,
            decision,
            legal,
        });
    }
    Ok((net.model.identity.clone(), pairs))
}

fn delta(label: &str, a: &[f32], b: &[f32]) -> anyhow::Result<()> {
    ensure!(
        a.len() == b.len() && !a.is_empty(),
        "invalid {label} lengths"
    );
    let diffs = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| (f64::from(x) - f64::from(y)).abs());
    let max = diffs.clone().fold(0.0, f64::max);
    let mean = diffs.sum::<f64>() / f64::from(u32::try_from(a.len())?);
    eprintln!(
        "{label} n={} max_abs={max:.6e} mean_abs={mean:.6e}",
        a.len()
    );
    Ok(())
}

fn compare(cpu: &Pair, core: &Pair) -> anyhow::Result<()> {
    ensure!(cpu.legal == core.legal, "different legal menus");
    let legal = |pair: &Pair| {
        pair.decision
            .cand_logits
            .iter()
            .zip(&pair.legal)
            .filter_map(|(&value, &offered)| offered.then_some(value))
            .collect::<Vec<_>>()
    };
    let best = |pair: &Pair| {
        (0..pair.legal.len())
            .filter(|&i| pair.legal[i])
            .max_by(|&i, &j| pair.decision.cand_logits[i].total_cmp(&pair.decision.cand_logits[j]))
            .context("empty decision")
    };
    let (reference, actual) = (best(cpu)?, best(core)?);
    eprintln!(
        "C={} argmax CPU={reference} CoreML={actual}",
        cpu.legal.len()
    );
    delta("K0 H", &cpu.observed.h_out, &core.observed.h_out)?;
    delta("K11 H", &cpu.decision.h_out, &core.decision.h_out)?;
    delta("K11 legal logits", &legal(cpu), &legal(core))?;
    delta(
        "K11 pair logits",
        &cpu.decision.pair_logits,
        &core.decision.pair_logits,
    )?;
    let values = |pair: &Pair| [pair.observed.value, pair.decision.value];
    delta("K0/K11 values", &values(cpu), &values(core))?;
    // Same value-head guard as the real-export cross-precision batch test.
    ensure!(
        values(cpu)
            .into_iter()
            .zip(values(core))
            .all(|(a, b)| (a - b).abs() < 0.02),
        "value drift"
    );
    ensure!(reference == actual, "legal argmax differs");
    Ok(())
}

fn parity(overflow: bool) -> anyhow::Result<()> {
    let _guard = EXPORT
        .lock()
        .map_err(|_| anyhow::anyhow!("earlier export test panicked"))?;
    let path = std::env::var_os("BAYLEE_G3_EXPORT").context("set BAYLEE_G3_EXPORT")?;
    let device = match std::env::var("BAYLEE_G3_COREML_UNIT")?.as_str() {
        "gpu" => Device::Gpu,
        "npu" => Device::Npu,
        "all" => Device::Accelerator,
        _ => anyhow::bail!("BAYLEE_G3_COREML_UNIT must be gpu, npu or all"),
    };
    let (reference, cpu) = exercise(Path::new(&path), Device::Cpu, overflow)?;
    let (identity, core) = exercise(Path::new(&path), device, overflow)?;
    ensure!(
        reference == identity && cpu.len() == core.len(),
        "different G3 runs"
    );
    for (a, b) in cpu.iter().zip(&core) {
        compare(a, b)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires Core ML, BAYLEE_G3_EXPORT and BAYLEE_G3_COREML_UNIT"]
fn g3_coreml_parity() -> anyhow::Result<()> {
    parity(false)
}

#[test]
#[ignore = "requires Core ML, BAYLEE_G3_EXPORT and BAYLEE_G3_COREML_UNIT"]
fn g3_coreml_overflow_parity() -> anyhow::Result<()> {
    parity(true)
}
