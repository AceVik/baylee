//! Process-wide ONNX Runtime [`Environment`] and multi-hardware [`Session`] factory.

use std::path::Path;
use std::sync::OnceLock;

use anyhow::Context as _;
use ort::environment::Environment;
use ort::ep::ExecutionProviderDispatch;
use ort::session::Session;
use ort::session::builder::{
    AutoDevicePolicy, BuilderResult, GraphOptimizationLevel, SessionBuilder,
};

use crate::hardware::{AcceleratorKind, HardwareConfig};

#[cfg(all(feature = "coreml", unix))]
mod coreml;
mod placement;

// PLATFORM(apple): Only the native Core ML provider has a private cache.
#[cfg(all(feature = "coreml", target_vendor = "apple", unix))]
pub use coreml::{read_coreml_hint, write_coreml_hint};

/// No Core ML selection hint is available in this build.
#[cfg(not(all(feature = "coreml", target_vendor = "apple", unix)))]
#[must_use]
pub fn read_coreml_hint(_key: &str) -> Option<(crate::selection::Device, usize)> {
    None
}

/// Ignore Core ML selection hints in builds without native Core ML caching.
#[cfg(not(all(feature = "coreml", target_vendor = "apple", unix)))]
pub fn write_coreml_hint(_key: &str, _device: crate::selection::Device, _choice: usize) {}

fn ort_error(err: impl std::fmt::Display) -> anyhow::Error {
    anyhow::anyhow!("{err}")
}

/// Returns the process-wide ONNX Runtime [`Environment`], initializing it on first use.
///
/// # Errors
/// When ONNX Runtime fails to initialize its global environment.
pub fn environment() -> Result<&'static Environment, ort::Error> {
    static ENVIRONMENT: OnceLock<Environment> = OnceLock::new();
    if let Some(env) = ENVIRONMENT.get() {
        return Ok(env);
    }
    let made = ort::init().with_name("baylee-driver").build()?;
    Ok(ENVIRONMENT.get_or_init(|| made))
}

#[allow(
    dead_code,
    reason = "Used when one or more hardware EP features are enabled"
)]
fn dispatch_policy(ep: ExecutionProviderDispatch, strict: bool) -> ExecutionProviderDispatch {
    if strict {
        ep.error_on_failure()
    } else {
        ep.fail_silently()
    }
}

#[derive(Default)]
struct Providers {
    entries: Vec<ExecutionProviderDispatch>,
    // Keep the cache exclusively held until ORT finishes compiling the graph.
    #[cfg(all(feature = "coreml", unix))]
    cache: Option<coreml::Cache>,
}

impl Providers {
    fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[allow(
    unused_variables,
    unused_mut,
    clippy::too_many_lines,
    clippy::unnecessary_wraps,
    reason = "Hardware dispatch arms depend on which accelerator features are compiled; with every one compiled nothing can fail"
)]
fn build_execution_providers(
    hw: &HardwareConfig,
    accel: AcceleratorKind,
) -> anyhow::Result<Providers> {
    let strict = !hw.graceful_cpu_fallback;
    let mut providers = Providers::default();
    let eps = &mut providers.entries;
    match accel {
        AcceleratorKind::OpenVino => {
            #[cfg(feature = "openvino")]
            {
                eps.push(dispatch_policy(
                    ort::ep::OpenVINO::default()
                        .with_device_type(&hw.openvino_device)
                        .build(),
                    strict,
                ));
            }
            #[cfg(not(feature = "openvino"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'openvino' requested, but baylee-driver was built without --features openvino"
            );
        }
        AcceleratorKind::CoreMl => {
            #[cfg(feature = "coreml")]
            {
                use crate::selection::Device;
                use ort::ep::coreml::{ComputeUnits, ModelFormat};
                let mut ep = ort::ep::CoreML::default();
                if let Some(device) = hw.device {
                    let units = match device {
                        Device::Npu => ComputeUnits::CPUAndNeuralEngine,
                        Device::Gpu => ComputeUnits::CPUAndGPU,
                        Device::Accelerator => ComputeUnits::All,
                        Device::Cpu => anyhow::bail!("invalid CoreML device"),
                    };
                    ep = ep
                        .with_model_format(ModelFormat::MLProgram)
                        .with_compute_units(units);
                }
                #[cfg(unix)]
                if let Some(cache) = coreml::Cache::open(hw)? {
                    ep = ep.with_model_cache_dir(cache.path());
                    providers.cache = Some(cache);
                }
                eps.push(dispatch_policy(ep.build(), strict));
            }
            #[cfg(not(feature = "coreml"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'coreml' requested, but baylee-driver was built without --features coreml"
            );
        }
        AcceleratorKind::DirectMl => {
            #[cfg(feature = "directml")]
            {
                use crate::selection::Device;
                use ort::ep::directml::{DeviceFilter, PerformancePreference};
                let mut ep = ort::ep::DirectML::default();
                if let Some(device) = hw.device {
                    let filter = match device {
                        Device::Npu => DeviceFilter::Npu,
                        Device::Gpu => DeviceFilter::Gpu,
                        _ => anyhow::bail!("invalid DirectML device"),
                    };
                    ep = ep
                        .with_device_filter(filter)
                        .with_performance_preference(PerformancePreference::HighPerformance);
                }
                eps.push(dispatch_policy(ep.build(), strict));
            }
            #[cfg(not(feature = "directml"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'directml' requested, but baylee-driver was built without --features directml"
            );
        }
        AcceleratorKind::TensorRt => {
            #[cfg(feature = "tensorrt")]
            {
                eps.push(dispatch_policy(
                    ort::ep::TensorRT::default().build(),
                    strict,
                ));
            }
            #[cfg(not(feature = "tensorrt"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'tensorrt' requested, but baylee-driver was built without --features tensorrt"
            );
        }
        AcceleratorKind::Cuda => {
            #[cfg(feature = "cuda")]
            {
                eps.push(dispatch_policy(
                    ort::ep::CUDA::default().with_tf32(hw.allow_tf32).build(),
                    strict,
                ));
            }
            #[cfg(not(feature = "cuda"))]
            anyhow::ensure!(
                !strict,
                "BAYLEE_EP=cuda requires a binary built with --features cuda / onnx-cuda"
            );
        }
        AcceleratorKind::Rocm => {
            #[cfg(feature = "rocm")]
            {
                eps.push(dispatch_policy(ort::ep::ROCm::default().build(), strict));
            }
            #[cfg(not(feature = "rocm"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'rocm' requested, but baylee-driver was built without --features rocm"
            );
        }
        AcceleratorKind::MiGraphX => {
            #[cfg(feature = "migraphx")]
            {
                eps.push(dispatch_policy(
                    ort::ep::MIGraphX::default().build(),
                    strict,
                ));
            }
            #[cfg(not(feature = "migraphx"))]
            anyhow::ensure!(
                !strict,
                "BAYLEE_EP=migraphx requires baylee-driver/migraphx or baylee-train/onnx-migraphx"
            );
        }
        AcceleratorKind::VitisAi => {
            #[cfg(feature = "vitis")]
            {
                eps.push(dispatch_policy(ort::ep::Vitis::default().build(), strict));
            }
            #[cfg(not(feature = "vitis"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'vitis' requested, but baylee-driver was built without --features vitis"
            );
        }
        AcceleratorKind::Qnn => {
            #[cfg(feature = "qnn")]
            {
                use ort::ep::ArbitrarilyConfigurableExecutionProvider as _;
                let mut ep = ort::ep::QNN::default();
                if hw.device.is_some() {
                    ep = ep.with_arbitrary_config("backend_type", "htp");
                }
                eps.push(dispatch_policy(ep.build(), strict));
            }
            #[cfg(not(feature = "qnn"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'qnn' requested, but baylee-driver was built without --features qnn"
            );
        }
        AcceleratorKind::NnApi => {
            #[cfg(feature = "nnapi")]
            {
                eps.push(dispatch_policy(
                    ort::ep::NNAPI::default()
                        .with_disable_cpu(hw.device.is_some())
                        .build(),
                    strict,
                ));
            }
            #[cfg(not(feature = "nnapi"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'nnapi' requested, but baylee-driver was built without --features nnapi"
            );
        }
        AcceleratorKind::WebGpu => {
            #[cfg(feature = "webgpu")]
            {
                eps.push(dispatch_policy(ort::ep::WebGPU::default().build(), strict));
            }
            #[cfg(not(feature = "webgpu"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'webgpu' requested, but baylee-driver was built without --features webgpu"
            );
        }
        AcceleratorKind::OneDnn => {
            #[cfg(feature = "onednn")]
            {
                eps.push(dispatch_policy(ort::ep::OneDNN::default().build(), strict));
            }
            #[cfg(not(feature = "onednn"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'onednn' requested, but baylee-driver was built without --features onednn"
            );
        }
        AcceleratorKind::Xnnpack => {
            #[cfg(feature = "xnnpack")]
            {
                eps.push(dispatch_policy(ort::ep::XNNPACK::default().build(), strict));
            }
            #[cfg(not(feature = "xnnpack"))]
            anyhow::ensure!(
                !strict,
                "Accelerator 'xnnpack' requested, but baylee-driver was built without --features xnnpack"
            );
        }
        AcceleratorKind::Auto | AcceleratorKind::Cpu => {}
    }
    Ok(providers)
}

// error_on_failure covers registration only. ORT checks for CPU-assigned
// nodes while partitioning ONNX graphs. Its prepartitioned ORT format takes
// a different load path, so keep strict MIGraphX sessions on the ONNX path.
fn require_migraphx_graph(builder: SessionBuilder) -> anyhow::Result<SessionBuilder> {
    builder
        .with_config_entry("session.load_model_format", "ONNX")
        .map_err(ort_error)
        .context("selecting the ONNX graph loader for strict MIGraphX")?
        .with_disable_cpu_fallback()
        .map_err(ort_error)
        .context("disabling CPU graph fallback for strict MIGraphX")
}

/// Builds and commits an ONNX Runtime [`Session`] from `path` configured for `hw`.
/// Strict `MIGraphX` requires a fully supported ONNX graph.
///
/// # Errors
/// When the session builder, execution provider registration, or model loading fails.
pub fn build_session(
    path: &Path,
    hw: &HardwareConfig,
    worker_slots: usize,
) -> anyhow::Result<Session> {
    build_session_with(path, hw, worker_slots, Ok)
}

/// [`build_session`] with `adjust` applied to the builder after the
/// execution providers and threads are set, before the model is committed:
/// profiling or logging for a measurement (`hw_bench`).
/// The strict `MIGraphX` placement check is applied after `adjust`.
///
/// # Errors
/// As [`build_session`], or what `adjust` returns.
pub fn build_session_with(
    path: &Path,
    hw: &HardwareConfig,
    worker_slots: usize,
    adjust: impl FnOnce(SessionBuilder) -> BuilderResult,
) -> anyhow::Result<Session> {
    anyhow::ensure!(
        hw.coreml_cache_key.is_none(),
        "cached Core ML sessions require a graph verifier"
    );
    build_checked_session_with(path, hw, worker_slots, adjust, |_| Ok(()))
}

/// Like [`build_session_with`], with a final graph check before publishing
/// compiled artifacts. The caller verifies the exact source digest before
/// this call, then checks the input contract and digest again in `verify`.
///
/// # Errors
/// A session or verification failure leaves the cache entry unpublished.
pub fn build_checked_session_with(
    path: &Path,
    hw: &HardwareConfig,
    worker_slots: usize,
    adjust: impl FnOnce(SessionBuilder) -> BuilderResult,
    verify: impl FnOnce(&Session) -> anyhow::Result<()>,
) -> anyhow::Result<Session> {
    let accel = hw.effective_accelerator();
    let strict_migraphx = accel == AcceleratorKind::MiGraphX && !hw.graceful_cpu_fallback;
    let eps = build_execution_providers(hw, accel)?;
    let provider = eps.entries.first().map(ExecutionProviderDispatch::name);
    let intra_threads = hw.recommended_intra_threads(worker_slots);
    // ORT otherwise registers another EP by default (notably CoreML on macOS).
    // PreferCPU here suppresses that automatic choice. Manual registration
    // below still takes precedence, with strict placement checked at commit.
    let mut builder = Session::builder(environment().map_err(ort_error)?)
        .map_err(ort_error)?
        .with_auto_device(AutoDevicePolicy::PreferCPU)
        .map_err(ort_error)?;
    if !eps.is_empty() {
        let registration = builder
            .with_execution_providers(eps.entries)
            .map_err(ort_error);
        builder = if strict_migraphx {
            registration
                .context("registering MIGraphX with ONNX Runtime (CPU fallback disabled)")?
        } else {
            registration?
        };
    }
    let builder = builder
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(ort_error)?
        .with_intra_threads(intra_threads)
        .map_err(ort_error)?;
    let mut builder = adjust(builder).map_err(ort_error)?;
    if accel == AcceleratorKind::DirectMl {
        // DirectML forbids ORT memory patterns and parallel graph execution.
        builder = builder
            .with_memory_pattern(false)
            .map_err(ort_error)?
            .with_parallel_execution(false)
            .map_err(ort_error)?;
    }
    if strict_migraphx {
        let session = require_migraphx_graph(builder)?
            .commit_from_file(path)
            .with_context(|| {
                format!(
                    "loading {} on MIGraphX with CPU fallback disabled",
                    path.display()
                )
            })?;
        verify(&session)?;
        return Ok(session);
    }
    let probe = hw
        .device
        .is_some_and(|d| d != crate::selection::Device::Cpu);
    if probe {
        // Shape operations often need the host even on accelerated graphs.
        // Verify the actual assignment of matrix operations on both lanes.
        anyhow::ensure!(
            !hw.graceful_cpu_fallback,
            "a probe needs strict registration"
        );
        builder = builder
            .with_config_entry("session.load_model_format", "ONNX")
            .map_err(ort_error)?
            .with_config_entry("session.record_ep_graph_assignment_info", "1")
            .map_err(ort_error)?;
    }
    let session = builder
        .commit_from_file(path)
        .with_context(|| format!("loading {}", path.display()))?;
    if probe {
        placement::check(&session, provider.context("missing requested G3 provider")?)?;
    }
    verify(&session)?;
    #[cfg(all(feature = "coreml", unix))]
    if let Some(cache) = eps.cache {
        cache.publish()?;
    }
    Ok(session)
}

#[cfg(test)]
mod tests;
