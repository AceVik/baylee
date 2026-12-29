//! Multi-hardware Execution Provider discovery, precision routing, and thread
//! topology for client devices (macOS, Windows, Linux, mobile) and NPU servers.

use std::path::{Path, PathBuf};
use std::str::FromStr;

use anyhow::bail;
use serde::{Deserialize, Serialize};

/// Target hardware execution backend for Baylee AI inference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcceleratorKind {
    /// Ask the G3 selector to measure native accelerators first, then WebGPU,
    /// then CPU implementations. A compile-time hint alone cannot time a model.
    #[default]
    Auto,
    /// Intel AI Boost NPU / Arc GPU via `OpenVINO` (Intel Core Ultra devices).
    OpenVino,
    /// AMD Ryzen AI (XDNA) NPU via the `Vitis AI` provider. Ryzen AI's
    /// provider runs Phoenix (XDNA 1, the laptop's Ryzen 7 PRO 7840U) only on
    /// Windows, with INT8 graphs and the legacy `X1` backend; on Linux it
    /// supports Strix (XDNA 2) onward, which also runs BF16. Phoenix's AIE-ML
    /// tiles do INT8, INT16 and BF16 in hardware, reachable on Linux only
    /// through hand-written `mlir-aie` kernels, not through this provider.
    /// No INT8 graph or backend choice is built yet, so a session asked for
    /// it falls back to the CPU unless strict.
    VitisAi,
    /// Apple Neural Engine (ANE) and Apple Silicon GPU via `CoreML` (macOS / iOS).
    CoreMl,
    /// Windows DirectX 12 GPU and NPU via `DirectML` (AMD, Intel Arc, NVIDIA, Snapdragon X).
    DirectMl,
    /// NVIDIA `TensorRT` engine execution provider.
    TensorRt,
    /// NVIDIA CUDA execution provider (the build PC RTX 4070 Ti and player `GeForce` GPUs).
    Cuda,
    /// AMD `ROCm` execution provider (Radeon GPUs).
    Rocm,
    /// AMD `MIGraphX` execution provider, including the integrated Radeon 780M.
    MiGraphX,
    /// Qualcomm AI Engine Direct (Hexagon NPU).
    Qnn,
    /// Android Neural Networks API (mobile NPU/GPU).
    NnApi,
    /// Cross-platform WebGPU compute backend.
    WebGpu,
    /// Intel oneDNN SIMD accelerator.
    OneDnn,
    /// ARM/x86 XNNPACK SIMD accelerator.
    Xnnpack,
    /// Portable x86-64 AVX2 / ARM64 NEON CPU execution provider.
    Cpu,
}

impl AcceleratorKind {
    /// Short identifier used in CLI flags, `BAYLEE_EP`, and telemetry reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::OpenVino => "openvino",
            Self::VitisAi => "vitis",
            Self::CoreMl => "coreml",
            Self::DirectMl => "directml",
            Self::TensorRt => "tensorrt",
            Self::Cuda => "cuda",
            Self::Rocm => "rocm",
            Self::MiGraphX => "migraphx",
            Self::Qnn => "qnn",
            Self::NnApi => "nnapi",
            Self::WebGpu => "webgpu",
            Self::OneDnn => "onednn",
            Self::Xnnpack => "xnnpack",
            Self::Cpu => "cpu",
        }
    }

    /// Whether this execution provider executes IEEE-754 `FP16` (`MLFloat16`)
    /// graphs natively in hardware without per-operator software casts.
    ///
    /// Note: x86-64 `CPUExecutionProvider` (AVX2) executes `FP32` FMA natively
    /// and emulates `MLFloat16` via software casts, so `Cpu` and `OneDnn`
    /// prefer the `FP32` ONNX graph while still storing session `h_states` in
    /// `FP16` in RAM and on SSD.
    #[must_use]
    pub const fn prefers_fp16_graph(self) -> bool {
        match self {
            Self::OpenVino
            | Self::CoreMl
            | Self::DirectMl
            | Self::TensorRt
            | Self::Cuda
            | Self::Rocm
            | Self::MiGraphX
            | Self::Qnn
            | Self::NnApi
            | Self::WebGpu => true,
            // XDNA quantizes from the `FP32` graph; it has no `FP16` path.
            Self::Auto | Self::VitisAi | Self::OneDnn | Self::Xnnpack | Self::Cpu => false,
        }
    }

    /// Legacy compile-time hint for single-session callers without probe inputs.
    /// Use [`crate::selection`] for actual G3 device selection.
    #[must_use]
    pub fn resolve_auto(self) -> Self {
        if self != Self::Auto {
            return self;
        }
        Self::compiled_in_priority()
            .into_iter()
            .find_map(|(compiled, kind)| compiled.then_some(kind))
            .unwrap_or(Self::Cpu)
    }

    /// The backends [`AcceleratorKind::Auto`] may pick, NPU first, then GPU,
    /// each with whether this build carries it; the CPU is the last resort.
    pub(crate) fn compiled_in_priority() -> [(bool, Self); 13] {
        [
            (cfg!(feature = "openvino"), Self::OpenVino),
            (cfg!(feature = "vitis"), Self::VitisAi),
            (
                cfg!(all(feature = "coreml", target_vendor = "apple")),
                Self::CoreMl,
            ),
            (
                cfg!(all(feature = "directml", target_os = "windows")),
                Self::DirectMl,
            ),
            (cfg!(feature = "tensorrt"), Self::TensorRt),
            (cfg!(feature = "cuda"), Self::Cuda),
            (cfg!(feature = "rocm"), Self::Rocm),
            (cfg!(feature = "migraphx"), Self::MiGraphX),
            (cfg!(feature = "qnn"), Self::Qnn),
            // PLATFORM(android): NNAPI is an Android system API.
            (
                cfg!(all(feature = "nnapi", target_os = "android")),
                Self::NnApi,
            ),
            (cfg!(feature = "webgpu"), Self::WebGpu),
            (cfg!(feature = "onednn"), Self::OneDnn),
            (cfg!(feature = "xnnpack"), Self::Xnnpack),
        ]
    }
}

impl FromStr for AcceleratorKind {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" | "" => Ok(Self::Auto),
            "openvino" | "intel_npu" | "intel-npu" => Ok(Self::OpenVino),
            "vitis" | "vitisai" | "vitis_ai" | "amd_npu" | "amd-npu" | "xdna" | "ryzen_ai"
            | "ryzen-ai" => Ok(Self::VitisAi),
            // Every vendor's NPU has its own provider; a bare `npu` would
            // pick one by guess.
            "npu" => bail!(
                "'npu' names no single provider: use 'intel_npu' (OpenVINO), \
                 'amd_npu' (Vitis AI), 'ane' (CoreML) or 'qnn' (Snapdragon)"
            ),
            "coreml" | "ane" | "metal" | "apple" => Ok(Self::CoreMl),
            "directml" | "dml" | "dx12" => Ok(Self::DirectMl),
            "tensorrt" | "trt" => Ok(Self::TensorRt),
            "cuda" | "nvidia" => Ok(Self::Cuda),
            "rocm" | "hip" => Ok(Self::Rocm),
            "migraphx" => Ok(Self::MiGraphX),
            "qnn" | "qualcomm" | "snapdragon" => Ok(Self::Qnn),
            "nnapi" | "android" => Ok(Self::NnApi),
            "webgpu" | "wgpu" => Ok(Self::WebGpu),
            "onednn" | "dnnl" => Ok(Self::OneDnn),
            "xnnpack" => Ok(Self::Xnnpack),
            "cpu" | "avx2" | "neon" => Ok(Self::Cpu),
            other => bail!("unknown hardware accelerator '{other}'"),
        }
    }
}

/// Model graph precision selection policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphPrecision {
    /// Automatically picks `fp16` on NPU/GPU/ANE hardware and `fp32` on x86 AVX2 CPU.
    #[default]
    Auto,
    /// Forces the `FP16` (`175 MB`) ONNX graph if available.
    Fp16,
    /// Forces the `FP32` (`350 MB`) ONNX graph.
    Fp32,
}

/// Hardware execution configuration for a Baylee AI driver or multiplexer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareConfig {
    /// G3 Auto compares native NPU and GPU, then tries WebGPU, then CPU.
    pub accelerator: AcceleratorKind,
    /// Device constraint for a measured G3 candidate. Absent for legacy
    /// session builders and explicitly configured installations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<crate::selection::Device>,
    /// Digest of the verified graph, fixed dimensions and runtime contract.
    /// Only meaningful for a private, explicitly enabled Core ML cache.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coreml_cache_key: Option<String>,
    /// Graph precision policy (`Auto`, `Fp16`, or `Fp32`).
    pub precision: GraphPrecision,
    /// `OpenVINO` device string when `OpenVino` is active (e.g. `"NPU"`, `"GPU"`, `"AUTO:NPU,GPU,CPU"`).
    pub openvino_device: String,
    /// Intra-op threads per inference session (`0` = automatic topology sizing).
    pub intra_threads: usize,
    /// Whether CUDA TF32 tensor cores are allowed (`false` for strict rollout parity,
    /// `true` for live client/server play).
    pub allow_tf32: bool,
    /// Whether to fall back gracefully to `CPUExecutionProvider` if the
    /// requested hardware accelerator fails to initialize on a player's device.
    pub graceful_cpu_fallback: bool,
}

impl Default for HardwareConfig {
    fn default() -> Self {
        let accelerator = std::env::var("BAYLEE_EP")
            .ok()
            .and_then(|val| AcceleratorKind::from_str(&val).ok())
            .unwrap_or(AcceleratorKind::Auto);
        Self {
            accelerator,
            device: None,
            coreml_cache_key: None,
            precision: GraphPrecision::Auto,
            openvino_device: "AUTO:NPU,GPU,CPU".to_owned(),
            intra_threads: 0,
            allow_tf32: false,
            graceful_cpu_fallback: true,
        }
    }
}

impl HardwareConfig {
    /// Effective accelerator after resolving `Auto`.
    #[must_use]
    pub fn effective_accelerator(&self) -> AcceleratorKind {
        self.accelerator.resolve_auto()
    }

    /// Computes the optimal intra-op thread count per worker session given
    /// `worker_slots` concurrent sessions.
    #[must_use]
    pub fn recommended_intra_threads(&self, worker_slots: usize) -> usize {
        if self.intra_threads > 0 {
            return self.intra_threads;
        }
        let accel = self.effective_accelerator();
        if accel != AcceleratorKind::Cpu && accel != AcceleratorKind::OneDnn {
            return 1;
        }
        let cores = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);
        let slots = worker_slots.max(1);
        (cores / slots).clamp(1, 4)
    }

    /// Resolves the best ONNX model directory (`model/` vs `model/fp16` or
    /// `model-fp16/`) for the active hardware accelerator.
    #[must_use]
    pub fn resolve_model_dir(&self, requested: &Path) -> PathBuf {
        let want_fp16 = match self.precision {
            GraphPrecision::Fp16 => true,
            GraphPrecision::Fp32 => false,
            GraphPrecision::Auto => self.effective_accelerator().prefers_fp16_graph(),
        };
        if !want_fp16 {
            return requested.to_path_buf();
        }
        let nested_fp16 = requested.join("fp16");
        if nested_fp16.join("model.onnx.json").is_file() {
            return nested_fp16;
        }
        if let Some(name) = requested.file_name().and_then(|n| n.to_str()) {
            let sibling = requested.with_file_name(format!("{name}-fp16"));
            if sibling.join("model.onnx.json").is_file() {
                return sibling;
            }
        }
        requested.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_accelerator_aliases_and_precision_preferences() {
        assert_eq!(
            AcceleratorKind::from_str("intel_npu").unwrap(),
            AcceleratorKind::OpenVino
        );
        for amd in ["amd_npu", "xdna", "vitis", "ryzen-ai"] {
            assert_eq!(
                AcceleratorKind::from_str(amd).unwrap(),
                AcceleratorKind::VitisAi
            );
        }
        let bare = AcceleratorKind::from_str("npu").unwrap_err().to_string();
        assert!(
            bare.contains("amd_npu") && bare.contains("intel_npu"),
            "{bare}"
        );
        assert_eq!(
            AcceleratorKind::from_str(AcceleratorKind::VitisAi.as_str()).unwrap(),
            AcceleratorKind::VitisAi
        );
        assert!(!AcceleratorKind::VitisAi.prefers_fp16_graph());
        assert_eq!(
            AcceleratorKind::from_str("coreml").unwrap(),
            AcceleratorKind::CoreMl
        );
        assert_eq!(
            AcceleratorKind::from_str("directml").unwrap(),
            AcceleratorKind::DirectMl
        );
        assert_eq!(
            AcceleratorKind::from_str("cuda").unwrap(),
            AcceleratorKind::Cuda
        );
        assert_eq!(
            AcceleratorKind::from_str("cpu").unwrap(),
            AcceleratorKind::Cpu
        );
        assert!(AcceleratorKind::OpenVino.prefers_fp16_graph());
        assert!(AcceleratorKind::CoreMl.prefers_fp16_graph());
        assert!(AcceleratorKind::DirectMl.prefers_fp16_graph());
        assert!(AcceleratorKind::Cuda.prefers_fp16_graph());
        assert!(!AcceleratorKind::Cpu.prefers_fp16_graph());
    }

    #[test]
    fn auto_picks_the_first_compiled_backend_or_the_cpu() {
        let first = AcceleratorKind::compiled_in_priority()
            .into_iter()
            .find_map(|(compiled, kind)| compiled.then_some(kind));
        assert_eq!(
            AcceleratorKind::Auto.resolve_auto(),
            first.unwrap_or(AcceleratorKind::Cpu)
        );
        assert_eq!(
            AcceleratorKind::MiGraphX.resolve_auto(),
            AcceleratorKind::MiGraphX
        );
    }
}
