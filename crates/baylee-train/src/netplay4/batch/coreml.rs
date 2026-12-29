//! Compile one small, fixed ML Program per active depth. A larger call
//! stays in its original FIFO and carries the complete packed row and H.

use super::{
    BatchLimits4, BatchedNet4, Provider, StepOutputs, StepRow, abi, identity,
    load_session_with_hardware, run_rows,
};
use crate::netplay4::{ModelFiles, fixed_g3, inference::Extents};
use anyhow::{Context as _, ensure};
use baylee_driver::{
    AcceleratorKind as Ep, GraphPrecision, HardwareConfig,
    selection::{Device, select_from, targets},
};
use ort::session::Session;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::time::Instant;

pub(super) const SHAPE: Extents = Extents {
    entities: 64,
    edges: 48,
    candidates: 32,
    pairs: 32,
    entity_rules: 8,
    candidate_rules: 8,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Fallback {
    Pinned,
    WebGpu,
    WebGpuThenCpu,
}

impl Fallback {
    fn for_request(request: &HardwareConfig) -> Self {
        if request.graceful_cpu_fallback {
            Self::WebGpuThenCpu
        } else if request.accelerator == Ep::Auto {
            Self::WebGpu
        } else {
            Self::Pinned
        }
    }
}

impl BatchedNet4 {
    /// Optional for hosts that can keep two extra dynamic sessions resident.
    /// Only prepare the actual winner, never another candidate during timing.
    pub(super) fn prepare_overflow(&self) -> anyhow::Result<()> {
        let Provider::CoreMl { overflow, .. } = self.provider else {
            return Ok(());
        };
        if overflow == Fallback::Pinned {
            return Ok(());
        }
        match std::env::var("BAYLEE_COREML_PREWARM").as_deref() {
            Err(std::env::VarError::NotPresent) | Ok("0") => Ok(()),
            Ok("1") => self.probe_wide_g3_pair(SHAPE),
            _ => anyhow::bail!("BAYLEE_COREML_PREWARM must be 0 or 1"),
        }
    }

    /// An explicitly requested provider may still allow a portable retry.
    /// Auto handles failed candidates itself, outside this function.
    pub(super) fn requested_coreml(
        model: ModelFiles,
        request: &HardwareConfig,
        depth: u8,
        limits: BatchLimits4,
        slots: usize,
    ) -> anyhow::Result<Self> {
        ensure!(
            model.identity.uses_g3_depths()
                && model.encoder_version == 11
                && model.identity.precision.is_none()
                && request.precision != GraphPrecision::Fp16,
            "fixed Core ML requires an FP32 Encoder 11 G3 export"
        );
        model.identity.validate_thinking_steps(depth)?;
        ensure!(
            request.device != Some(Device::Cpu),
            "invalid Core ML device"
        );
        if !request.graceful_cpu_fallback {
            return Self::coreml_g3(model, request, request, depth);
        }
        let unit = request.device.unwrap_or(Device::Accelerator);
        let mut inventory = targets([Ep::CoreMl, Ep::WebGpu, Ep::Cpu]);
        inventory.retain(|t| t.provider != Ep::CoreMl || t.device == unit);
        let base = HardwareConfig {
            accelerator: Ep::Auto,
            coreml_cache_key: None,
            ..request.clone()
        };
        let selection = select_from(
            &base,
            &inventory,
            |candidate| {
                if candidate.accelerator == Ep::CoreMl {
                    return Self::coreml_g3(model.clone(), candidate, request, depth);
                }
                let mut net = Self::driver(model.clone(), limits, candidate, slots);
                net.open_g3_lanes(depth)?;
                Ok(net)
            },
            |net| {
                let start = Instant::now();
                let choice = net.probe_g3_pair(depth)?;
                Ok((start.elapsed(), choice))
            },
        )?;
        if selection.target.provider != Ep::CoreMl {
            eprintln!("G3 Core ML unavailable, selected {:?}", selection.target);
        }
        Ok(selection.model)
    }

    pub(super) fn coreml_g3(
        model: ModelFiles,
        candidate: &HardwareConfig,
        request: &HardwareConfig,
        depth: u8,
    ) -> anyhow::Result<Self> {
        let hw = HardwareConfig {
            device: Some(candidate.device.unwrap_or(Device::Accelerator)),
            precision: GraphPrecision::Fp32,
            graceful_cpu_fallback: false,
            coreml_cache_key: None,
            ..candidate.clone()
        };
        let mut net = Self::driver(model, BatchLimits4::for_rows(1), &hw, 1);
        net.provider = Provider::CoreMl {
            hw,
            overflow: Fallback::for_request(request),
        };
        net.open_g3_lanes(depth)?;
        Ok(net)
    }
}

fn cache_key(
    graph: &str,
    depth: u8,
    shape: Extents,
    device: Option<Device>,
    runtime: &str,
) -> String {
    let fingerprint =
        format!("baylee-g3-mlprogram-v1|{graph}|{depth}|{shape:?}|{device:?}|{runtime}");
    identity::hex_digest(&Sha256::digest(fingerprint.as_bytes()))
}

// This only identifies a previous timing result. The graph cache and all
// load-time checks are still applied separately to each member of the pair.
pub(super) fn pair_key(model: &ModelFiles, depth: u8, hw: &HardwareConfig) -> Option<String> {
    std::env::var_os("BAYLEE_COREML_CACHE_DIR")?;
    let graphs = &model.identity.depth_graph_sha256;
    let pair = format!(
        "probe-v1|{}|{}|{}|{}",
        graphs.get(&0)?,
        graphs.get(&depth)?,
        model.identity.metadata_sha256,
        hw.recommended_intra_threads(1)
    );
    Some(cache_key(&pair, depth, SHAPE, None, ort::info()))
}

pub(super) fn open(
    model: &ModelFiles,
    path: &Path,
    hw: &HardwareConfig,
    depth: u8,
) -> anyhow::Result<Session> {
    if depth != 0 {
        model.identity.validate_thinking_steps(depth)?;
    }
    let digest = model
        .identity
        .depth_graph_sha256
        .get(&depth)
        .context("missing G3 graph digest")?;
    let mut hw = hw.clone();
    hw.coreml_cache_key = Some(cache_key(digest, depth, SHAPE, hw.device, ort::info()));
    fixed_g3::open(path, &hw, depth, model.d_model, SHAPE, || {
        identity::verify_depth_graph(path, depth, &model.identity)
    })
}

/// One lazy, dynamic session at most. A failed WebGPU session is dropped
/// before a CPU retry, and never reopened for each subsequent large row.
pub(super) struct Overflow {
    files: ModelFiles,
    depth: u8,
    hardware: HardwareConfig,
    allow_cpu: bool,
    session: Option<Session>,
    unavailable: Option<String>,
}

impl Overflow {
    pub(super) fn new(
        model: &ModelFiles,
        depth: u8,
        hw: &HardwareConfig,
        fallback: Fallback,
    ) -> Self {
        Self {
            files: model.clone(),
            depth,
            hardware: HardwareConfig {
                accelerator: Ep::WebGpu,
                device: Some(Device::Gpu),
                coreml_cache_key: None,
                graceful_cpu_fallback: false,
                ..hw.clone()
            },
            allow_cpu: fallback == Fallback::WebGpuThenCpu,
            session: None,
            unavailable: (fallback == Fallback::Pinned).then(|| "Core ML is pinned".to_owned()),
        }
    }

    fn open(&self) -> anyhow::Result<Session> {
        let path = self
            .files
            .model_dir
            .join(format!("model.k{}.onnx", self.depth));
        identity::verify_depth_graph(&path, self.depth, &self.files.identity)?;
        let session = load_session_with_hardware(&path, &self.hardware, 1)?;
        abi::validate(&session, self.files.encoder_version)?;
        identity::verify_depth_graph(&path, self.depth, &self.files.identity)?;
        Ok(session)
    }

    fn attempt(&mut self, row: &StepRow) -> anyhow::Result<Vec<StepOutputs>> {
        if self.session.is_none() {
            self.session = Some(self.open()?);
            eprintln!(
                "G3 K{} Core ML overflow on {:?}",
                self.depth, self.hardware.accelerator
            );
        }
        let session = self
            .session
            .as_mut()
            .context("missing G3 overflow session")?;
        run_rows(session, &[row], self.files.d_model)
    }

    pub(super) fn run(&mut self, row: &StepRow) -> anyhow::Result<Vec<StepOutputs>> {
        ensure!(self.depth == row.k_val, "mismatched G3 overflow depth");
        if let Some(reason) = &self.unavailable {
            anyhow::bail!("no dynamic G3 backend available: {reason}");
        }
        let first = self.attempt(row);
        if first.is_ok() || self.hardware.accelerator != Ep::WebGpu {
            return first;
        }
        self.session = None;
        if !self.allow_cpu {
            self.unavailable = first.as_ref().err().map(|error| format!("{error:#}"));
            return first;
        }
        self.hardware.accelerator = Ep::Cpu;
        self.hardware.device = Some(Device::Cpu);
        self.attempt(row)
            .with_context(|| format!("WebGPU overflow failed: {:?}", first.err()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coreml_cache_separates_graph_runtime_device_depth_and_extents() {
        let gpu = Some(Device::Gpu);
        let k = cache_key("a", 11, SHAPE, gpu, "v1");
        assert_eq!(k.len(), 64);
        assert_eq!(k, cache_key("a", 11, SHAPE, gpu, "v1"));
        assert_ne!(k, cache_key("b", 11, SHAPE, gpu, "v1"));
        assert_ne!(k, cache_key("a", 0, SHAPE, gpu, "v1"));
        assert_ne!(k, cache_key("a", 11, SHAPE, Some(Device::Npu), "v1"));
        assert_ne!(k, cache_key("a", 11, SHAPE, gpu, "v2"));
        assert_ne!(
            k,
            cache_key(
                "a",
                11,
                Extents {
                    candidate_rules: 9,
                    ..SHAPE
                },
                gpu,
                "v1"
            )
        );
    }

    #[test]
    fn coreml_uses_the_callers_overflow_policy() {
        let mut request = HardwareConfig {
            accelerator: Ep::CoreMl,
            graceful_cpu_fallback: false,
            ..HardwareConfig::default()
        };
        assert_eq!(Fallback::for_request(&request), Fallback::Pinned);
        request.accelerator = Ep::Auto;
        assert_eq!(Fallback::for_request(&request), Fallback::WebGpu);
        request.graceful_cpu_fallback = true;
        assert_eq!(Fallback::for_request(&request), Fallback::WebGpuThenCpu);
    }
}
