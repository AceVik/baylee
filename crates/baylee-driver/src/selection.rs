//! G3 start-up selection. Only one candidate holds model weights at a time.
//! Timings cover one completed observation and decision, including readback.
//! The opener binds both graphs to the same export and device. Call it off
//! the rendering thread, once per model, decision depth and device setup.

use crate::{AcceleratorKind as Ep, GraphPrecision, HardwareConfig};
use anyhow::{Context as _, ensure};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Device constraint within a provider. The provider may expose a combined
/// accelerator path, as NNAPI does.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Device {
    /// Dedicated neural accelerator.
    Npu,
    /// Integrated or discrete graphics.
    Gpu,
    /// Provider decides between hardware accelerators.
    Accelerator,
    /// Host implementation.
    Cpu,
}

/// A provider and the device it is asked to use.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Target {
    /// Concrete provider, never Auto.
    pub provider: Ep,
    /// Device constraint.
    pub device: Device,
}

/// Order of fallback. A fast measurement in a later group cannot displace
/// a working member of an earlier group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tier {
    /// Native GPU and NPU compete together.
    Native,
    /// WebGPU through a native or browser adapter.
    WebGpu,
    /// CPU including accelerated CPU libraries.
    Cpu,
}

impl Target {
    /// Fallback group for this candidate.
    #[must_use]
    pub fn tier(self) -> Tier {
        match self.provider {
            Ep::WebGpu => Tier::WebGpu,
            Ep::Cpu | Ep::Xnnpack | Ep::OneDnn => Tier::Cpu,
            _ => Tier::Native,
        }
    }

    fn config(self, base: &HardwareConfig) -> HardwareConfig {
        let mut hw = base.clone();
        hw.accelerator = self.provider;
        hw.device = Some(self.device);
        hw.graceful_cpu_fallback = false;
        // Compare the same verified release even beside a local FP16 export.
        hw.precision = GraphPrecision::Fp32;
        hw.allow_tf32 = false;
        if self.provider == Ep::OpenVino {
            hw.openvino_device = if self.device == Device::Npu {
                "NPU"
            } else {
                "GPU"
            }
            .into();
        }
        hw
    }
}

/// Concrete choices for an adapter's available providers. A browser can
/// advertise just WebGPU and its WASM CPU implementation. Merely compiling
/// a provider does not qualify it to win.
pub fn targets(providers: impl IntoIterator<Item = Ep>) -> Vec<Target> {
    let mut result = Vec::new();
    for provider in providers {
        let devices: &[Device] = match provider {
            Ep::Auto => &[],
            Ep::CoreMl => &[Device::Npu, Device::Accelerator, Device::Gpu],
            Ep::OpenVino | Ep::DirectMl => &[Device::Npu, Device::Gpu],
            Ep::Qnn | Ep::VitisAi => &[Device::Npu],
            Ep::NnApi => &[Device::Accelerator],
            Ep::Cpu | Ep::OneDnn | Ep::Xnnpack => &[Device::Cpu],
            Ep::WebGpu | Ep::Cuda | Ep::TensorRt | Ep::MiGraphX | Ep::Rocm => &[Device::Gpu],
        };
        for &device in devices {
            let target = Target { provider, device };
            if !result.contains(&target) {
                result.push(target);
            }
        }
    }
    result
}

/// Report for one candidate. Timings exclude loading and the first call.
#[derive(Debug, Serialize)]
pub struct Measurement {
    /// Candidate tested.
    pub target: Target,
    /// Median time for one synchronous K0 plus decision pair.
    pub median: Duration,
    /// Slowest warm pair, used as tie-breaker.
    pub slowest: Duration,
    /// Winning candidate index across every repetition.
    pub choice: usize,
}

/// A live, warmed model and its diagnostic measurements.
pub struct Selection<T> {
    /// Open worker for the selected pair of graphs.
    pub model: T,
    /// Selected hardware.
    pub target: Target,
    /// Successful timings, fastest first.
    pub measured: Vec<Measurement>,
    /// Candidates rejected during initialization, measurement or re-opening.
    pub rejected: Vec<(Target, String)>,
}

/// Probe with the compiled native providers, from fastest working native
/// accelerator to WebGPU to CPU. With CPU fallback disabled the CPU tier is
/// omitted. Explicit deployments use their dedicated loader.
///
/// # Errors
/// Rejects an explicit provider, mismatched probe answers, invalid timings
/// or failure to open any usable pair. Failed candidates remain isolated.
pub fn select_g3<T>(
    base: &HardwareConfig,
    open: impl FnMut(&HardwareConfig) -> anyhow::Result<T>,
    run: impl FnMut(&mut T) -> anyhow::Result<(Duration, usize)>,
) -> anyhow::Result<Selection<T>> {
    select_g3_with_hint(base, None, open, run)
}

/// Recheck a previous Core ML winner before recompiling every Apple
/// configuration. An obsolete hint cannot bypass any other native provider,
/// skip warm measurements or change the previously verified answer.
///
/// # Errors
/// As [`select_g3`]. A failed hint falls back to the remaining candidates.
pub fn select_g3_with_hint<T>(
    base: &HardwareConfig,
    hint: Option<(Device, usize)>,
    open: impl FnMut(&HardwareConfig) -> anyhow::Result<T>,
    run: impl FnMut(&mut T) -> anyhow::Result<(Duration, usize)>,
) -> anyhow::Result<Selection<T>> {
    let available = Ep::compiled_in_priority()
        .into_iter()
        .filter_map(|(built, ep)| built.then_some(ep))
        .chain([Ep::Cpu]);
    select_hinted(base, targets(available), hint, open, run)
}

fn select_hinted<T>(
    base: &HardwareConfig,
    mut inventory: Vec<Target>,
    hint: Option<(Device, usize)>,
    mut open: impl FnMut(&HardwareConfig) -> anyhow::Result<T>,
    mut run: impl FnMut(&mut T) -> anyhow::Result<(Duration, usize)>,
) -> anyhow::Result<Selection<T>> {
    let Some((device, choice)) = hint else {
        return select_from(base, &inventory, open, run);
    };
    let target = Target {
        provider: Ep::CoreMl,
        device,
    };
    if !inventory.contains(&target)
        || inventory
            .iter()
            .any(|t| t.tier() == Tier::Native && t.provider != Ep::CoreMl)
    {
        return select_from(base, &inventory, open, run);
    }
    let failure = match select_from(base, &[target], &mut open, &mut run) {
        Ok(winner) if winner.measured[0].choice == choice => return Ok(winner),
        Ok(_) => "cached Core ML winner changed its answer".to_owned(),
        Err(error) => format!("{error:#}"),
    };
    inventory.retain(|&t| t != target);
    let mut result = select_from(base, &inventory, open, run)?;
    result.rejected.insert(0, (target, failure));
    Ok(result)
}

/// As [`select_g3`], with an explicit inventory supplied by a runtime adapter.
/// `open` must check registration, graph compatibility and device constraints.
/// `run` must return only after validating both results for the same fixture.
///
/// # Errors
/// As [`select_g3`]. The function returns only after a successful warm run.
pub fn select_from<T>(
    base: &HardwareConfig,
    inventory: &[Target],
    mut open: impl FnMut(&HardwareConfig) -> anyhow::Result<T>,
    mut run: impl FnMut(&mut T) -> anyhow::Result<(Duration, usize)>,
) -> anyhow::Result<Selection<T>> {
    // Both callbacks are synchronous. Share the complete selection logic
    // with async adapters without an executor, a blocking wait or a spin loop.
    let task = select_from_async(
        base,
        inventory,
        async |cfg| open(cfg),
        async |model| run(model),
    );
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(task).poll(&mut context) {
        std::task::Poll::Ready(result) => result,
        std::task::Poll::Pending => anyhow::bail!("synchronous G3 adapter suspended"),
    }
}

/// Selection for asynchronous adapters such as browser WebGPU. The adapter
/// awaits device creation and readback and supplies its own monotonic timer.
/// The returned future can run on a single-threaded executor.
///
/// # Errors
/// As [`select_from`]. A failed device or readback rejects that candidate.
pub async fn select_from_async<T>(
    base: &HardwareConfig,
    inventory: &[Target],
    mut open: impl AsyncFnMut(&HardwareConfig) -> anyhow::Result<T>,
    mut run: impl AsyncFnMut(&mut T) -> anyhow::Result<(Duration, usize)>,
) -> anyhow::Result<Selection<T>> {
    ensure!(
        base.accelerator == Ep::Auto,
        "automatic G3 selection requires Auto"
    );
    let mut rejected = Vec::new();
    for tier in [Tier::Native, Tier::WebGpu, Tier::Cpu] {
        if tier == Tier::Cpu && !base.graceful_cpu_fallback {
            break;
        }
        let mut measured = Vec::new();
        let mut current = None;
        for &target in inventory.iter().filter(|t| t.tier() == tier) {
            ensure!(
                targets([target.provider]).contains(&target),
                "invalid G3 target"
            );
            // Release every lane before compiling another provider on shared RAM.
            drop(current.take());
            let mut try_one = async || -> anyhow::Result<_> {
                let mut model = open(&target.config(base)).await?;
                let (_, choice) = run(&mut model).await?;
                let mut times = [Duration::ZERO; 5];
                for elapsed in &mut times {
                    let (time, result) = run(&mut model).await?;
                    ensure!(result == choice, "G3 probe changed its answer");
                    ensure!(!time.is_zero(), "missing G3 timing");
                    *elapsed = time;
                }
                times.sort_unstable();
                Ok((
                    model,
                    Measurement {
                        target,
                        choice,
                        median: times[2],
                        slowest: times[4],
                    },
                ))
            };
            match try_one().await {
                Ok((model, timing)) => {
                    current = Some((target, model));
                    measured.push(timing);
                }
                Err(error) => rejected.push((target, format!("{error:#}"))),
            }
        }
        measured.sort_by_key(|m| (m.median, m.slowest));
        for winner in &measured {
            let target = winner.target;
            let warm = current.take().filter(|(t, _)| *t == target);
            let model = if let Some((_, model)) = warm {
                model
            } else {
                let reopened: anyhow::Result<T> = async {
                    let mut model = open(&target.config(base)).await?;
                    ensure!(
                        run(&mut model).await?.1 == winner.choice,
                        "G3 answer changed after re-open"
                    );
                    Ok(model)
                }
                .await;
                match reopened.context("re-opening G3 winner") {
                    Ok(model) => model,
                    Err(error) => {
                        rejected.push((target, format!("{error:#}")));
                        continue;
                    }
                }
            };
            return Ok(Selection {
                model,
                target,
                measured,
                rejected,
            });
        }
    }
    anyhow::bail!("no usable G3 device, rejected {rejected:?}")
}

#[cfg(test)]
mod tests;
