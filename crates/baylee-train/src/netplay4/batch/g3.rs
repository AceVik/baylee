//! A G3 driver opens its two requested graphs directly. The export's
//! default graph still participates in the identity of the complete set.

use super::{AcceleratorKind, Arc, BatchLimits4, BatchedNet4, HardwareConfig, Path, identity};
use crate::netplay4::{CatalogRead4, ModelFiles};
use anyhow::ensure;
use baylee_driver::ort_env::{read_coreml_hint, write_coreml_hint};
use baylee_driver::selection::{Selection, select_g3_with_hint};
use std::time::Instant;

impl BatchedNet4 {
    /// Select a G3 backend before joining a table. Measure K0 and the
    /// requested decision graph in sequence with identical synthetic data.
    /// No game state, private data or training checkpoint is required.
    ///
    /// # Errors
    /// Invalid release, unavailable hardware or failure of every probe.
    pub fn load_g3_auto(
        path: &Path,
        limits: BatchLimits4,
        catalog: impl Into<CatalogRead4>,
        hardware: &HardwareConfig,
        worker_slots: usize,
        thinking_steps: u8,
    ) -> anyhow::Result<Selection<Arc<Self>>> {
        Self::select_g3(
            path,
            limits,
            catalog.into(),
            hardware,
            worker_slots,
            thinking_steps,
            true,
        )
    }

    /// Repeat the complete selection even if a previous Core ML winner is known.
    ///
    /// # Errors
    /// As [`Self::load_g3_auto`].
    pub fn benchmark_g3(
        path: &Path,
        limits: BatchLimits4,
        catalog: impl Into<CatalogRead4>,
        hardware: &HardwareConfig,
        worker_slots: usize,
        thinking_steps: u8,
    ) -> anyhow::Result<Selection<Arc<Self>>> {
        Self::select_g3(
            path,
            limits,
            catalog.into(),
            hardware,
            worker_slots,
            thinking_steps,
            false,
        )
    }

    fn select_g3(
        path: &Path,
        limits: BatchLimits4,
        catalog: CatalogRead4,
        hardware: &HardwareConfig,
        worker_slots: usize,
        thinking_steps: u8,
        reuse_winner: bool,
    ) -> anyhow::Result<Selection<Arc<Self>>> {
        let (files, _) = ModelFiles::read(path, catalog)?;
        ensure!(
            files.encoder_version == 11
                && files.identity.uses_g3_depths()
                && files.identity.precision.is_none(),
            "expected an FP32 Encoder 11 G3 export"
        );
        files.identity.validate_thinking_steps(thinking_steps)?;
        ensure!(
            limits.max_rows > 0 && limits.token_budget > 0,
            "empty G3 batch limits"
        );
        let key = super::coreml::pair_key(&files, thinking_steps, hardware);
        let hint = key
            .as_deref()
            .filter(|_| reuse_winner)
            .and_then(read_coreml_hint);
        let selected = select_g3_with_hint(
            hardware,
            hint,
            |hw| {
                if hw.accelerator == AcceleratorKind::MiGraphX {
                    // This provider may only use its two previously tested
                    // fixed shapes. Do not let Auto open the experimental profile.
                    ensure!(
                        !super::migraphx::large_enabled()?,
                        "automatic G3 selection excludes large MIGraphX"
                    );
                    let net = Self::load_migraphx_g3(path, catalog, hw, thinking_steps)?;
                    ensure!(net.model.identity == files.identity, "G3 export changed");
                    return Ok(net);
                }
                if hw.accelerator == AcceleratorKind::CoreMl {
                    return Self::coreml_g3(files.clone(), hw, hardware, thinking_steps)
                        .map(Arc::new);
                }
                // Share the verified catalog across probes. open_depth checks
                // the individual file digest again before loading each graph.
                let mut net = Self::driver(files.clone(), limits, hw, worker_slots);
                net.open_g3_lanes(thinking_steps)?;
                Ok(Arc::new(net))
            },
            |net| {
                let start = Instant::now();
                let best = net.probe_g3_pair(thinking_steps)?;
                Ok((start.elapsed(), best))
            },
        )?;
        selected.model.prepare_overflow()?;
        ensure!(
            identity::read_model(path)?.2 == files.identity,
            "model files changed during G3 hardware selection"
        );
        if let Some(key) = key
            && selected.target.provider == AcceleratorKind::CoreMl
            && selected.measured.len() == 3
            && selected.rejected.is_empty()
            && let Some(best) = selected.measured.first()
            && selected
                .measured
                .iter()
                .all(|m| m.target.provider == AcceleratorKind::CoreMl && m.choice == best.choice)
        {
            write_coreml_hint(&key, selected.target.device, best.choice);
        }
        Ok(selected)
    }

    /// Open G3 observation and decision lanes on an explicit provider, including
    /// the CPU. Players sharing the net start at the requested decision depth.
    ///
    /// # Errors
    /// Requires a G3 export, a supported decision depth, valid batch limits
    /// and two loadable graphs. Fixed-shape `MIGraphX` uses [`Self::load_migraphx_g3`].
    pub fn load_g3_with_hardware(
        path: &Path,
        limits: BatchLimits4,
        catalog: impl Into<CatalogRead4>,
        hardware: &HardwareConfig,
        worker_slots: usize,
        thinking_steps: u8,
    ) -> anyhow::Result<Arc<Self>> {
        ensure!(
            hardware.accelerator != AcceleratorKind::Auto,
            "select an explicit G3 execution provider"
        );
        Self::check_dynamic_driver(limits, hardware)?;
        let resolved = if hardware.accelerator == AcceleratorKind::CoreMl {
            // Compare the same FP32 model as Auto, even beside a legacy FP16 export.
            path.to_owned()
        } else {
            hardware.resolve_model_dir(path)
        };
        let (model, _) = ModelFiles::read(&resolved, catalog.into())?;
        let net = if hardware.accelerator == AcceleratorKind::CoreMl {
            Self::requested_coreml(model, hardware, thinking_steps, limits, worker_slots)?
        } else {
            let mut net = Self::driver(model, limits, hardware, worker_slots);
            net.open_g3_lanes(thinking_steps)?;
            net
        };
        net.prepare_overflow()?;
        ensure!(
            identity::read_model(&resolved)?.2 == net.model.identity,
            "model files changed while opening G3 sessions"
        );
        Ok(Arc::new(net))
    }

    pub(super) fn open_g3_lanes(&mut self, thinking_steps: u8) -> anyhow::Result<()> {
        ensure!(self.model.identity.uses_g3_depths(), "expected a G3 export");
        self.model
            .identity
            .validate_thinking_steps(thinking_steps)?;
        self.model.thinking_steps = thinking_steps;
        self.open_lanes([0, thinking_steps])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netplay4::NetPlayer4;
    use ort::editor::{Graph, Model, Node, ONNX_DOMAIN, Opset};
    use ort::session::Session;
    use ort::value::{Outlet, Shape, SymbolicDimensions, TensorElementType, ValueType};

    // A weightless graph with the Encoder 7 input ABI exercises real lane
    // creation on the CPU without a model export or any inference.
    fn write_graph(path: &Path) -> anyhow::Result<()> {
        let input = ValueType::Tensor {
            ty: TensorElementType::Float32,
            shape: Shape::new([1, 80]),
            dimension_symbols: SymbolicDimensions::empty(2),
        };
        let mut graph = Graph::new()?;
        graph.set_inputs([Outlet::new("global_feat", input.clone())])?;
        graph.set_outputs([Outlet::new("y", input)])?;
        graph.add_node(Node::new(
            "Relu",
            ONNX_DOMAIN,
            "relu",
            ["global_feat"],
            ["y"],
            [],
        )?)?;
        let mut model = Model::new([Opset::new(ONNX_DOMAIN, 13)?])?;
        model.set_graph(graph)?;
        let builder = Session::builder(baylee_driver::ort_env::environment()?)?
            .with_auto_device(ort::session::builder::AutoDevicePolicy::PreferCPU)
            .unwrap()
            .with_intra_threads(1)
            .unwrap()
            .with_optimized_model_path(path)
            .unwrap();
        model.into_session(&builder)?;
        Ok(())
    }

    #[test]
    fn g3_opens_only_observation_and_selected_depth() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let graph = dir.path().join("model.k0.onnx");
        write_graph(&graph)?;
        let digest = identity::file_digest(&graph)?;
        let mut identity = NetPlayer4::without_graphs(7, 8).model_identity;
        identity.onnx_sha256.clone_from(&digest);
        for depth in [0, 3, 5, 7, 11] {
            identity.depth_graph_sha256.insert(depth, digest.clone());
            if depth != 0 {
                std::fs::copy(&graph, dir.path().join(format!("model.k{depth}.onnx")))?;
            }
        }
        let hardware = HardwareConfig {
            accelerator: AcceleratorKind::Cpu,
            graceful_cpu_fallback: false,
            intra_threads: 1,
            ..HardwareConfig::default()
        };
        for depth in [3, 5, 7, 11] {
            let files = ModelFiles {
                model_dir: dir.path().to_owned(),
                rule_roots: None,
                encoder_version: 7,
                identity: identity.clone(),
                d_model: 8,
                thinking_steps: 3,
                states_confidence: true,
            };
            let mut net = BatchedNet4::driver(files, BatchLimits4::for_rows(1), &hardware, 1);
            assert!(net.open_g3_lanes(0).is_err());
            assert!(net.open_g3_lanes(4).is_err());
            assert!(net.by_depth().is_empty());
            net.open_g3_lanes(depth)?;
            assert_eq!(net.model.thinking_steps, depth);
            assert_eq!(net.by_depth().into_keys().collect::<Vec<_>>(), [0, depth]);
            assert!(net.lanes().values().all(|lane| lane.threads.len() == 1));
        }
        Ok(())
    }
}
