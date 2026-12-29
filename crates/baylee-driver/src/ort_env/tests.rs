use ort::editor::{Graph, Model, Node, ONNX_DOMAIN, Opset};
use ort::value::{Outlet, Shape, SymbolicDimensions, TensorElementType, ValueType};

use super::*;

// A real operator with a runtime input, so it cannot be folded into a constant.
fn relu() -> ort::Result<Model> {
    let tensor = ValueType::Tensor {
        ty: TensorElementType::Float32,
        shape: Shape::new([1]),
        dimension_symbols: SymbolicDimensions::empty(1),
    };
    let mut graph = Graph::new()?;
    graph.set_inputs([Outlet::new("x", tensor.clone())])?;
    graph.set_outputs([Outlet::new("y", tensor)])?;
    graph.add_node(Node::new("Relu", ONNX_DOMAIN, "relu", ["x"], ["y"], [])?)?;
    let mut model = Model::new([Opset::new(ONNX_DOMAIN, 13)?])?;
    model.set_graph(graph)?;
    Ok(model)
}

#[test]
fn cached_graph_needs_a_successful_post_commit_check() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("relu.onnx");
    let writer = Session::builder(environment()?)?
        .with_auto_device(AutoDevicePolicy::PreferCPU)
        .map_err(ort_error)?
        .with_optimized_model_path(&file)
        .map_err(ort_error)?;
    relu()?.into_session(&writer)?;
    let hw = HardwareConfig {
        accelerator: AcceleratorKind::Cpu,
        coreml_cache_key: Some("a".repeat(64)),
        ..HardwareConfig::default()
    };
    assert!(build_session(&file, &hw, 1).is_err());
    let error = build_checked_session_with(&file, &hw, 1, Ok, |session| {
        assert_eq!(session.inputs()[0].name(), "x");
        anyhow::bail!("source changed")
    })
    .unwrap_err();
    assert_eq!(error.to_string(), "source changed");
    let serialized = serde_json::to_value(hw)?;
    assert!(serialized.get("coreml_cache_key").is_none());
    Ok(())
}

#[test]
fn migraphx_placement_rejects_even_one_cpu_node() -> anyhow::Result<()> {
    // Omit all accelerators so the node must land on the implicit CPU EP.
    // An earlier benchmark override must not weaken the final placement check.
    // Exercise the file loader without ORT's automatic CoreML registration.
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("relu.onnx");
    let writer = Session::builder(environment()?)?
        .with_auto_device(AutoDevicePolicy::PreferCPU)
        .map_err(ort_error)?
        .with_intra_threads(1)
        .map_err(ort_error)?
        .with_optimized_model_path(&file)
        .map_err(ort_error)?;
    relu()?.into_session(&writer)?;
    let builder = Session::builder(environment()?)?
        .with_auto_device(AutoDevicePolicy::PreferCPU)
        .map_err(ort_error)?
        .with_intra_threads(1)
        .map_err(ort_error)?
        .with_config_entry("session.disable_cpu_ep_fallback", "0")
        .map_err(ort_error)?;
    builder.clone().commit_from_file(&file)?;
    let mut strict = require_migraphx_graph(builder)?;
    let error = strict.commit_from_file(&file).unwrap_err().to_string();
    assert!(error.contains("CPU EP"), "{error}");
    Ok(())
}

#[cfg(not(feature = "migraphx"))]
#[test]
fn missing_migraphx_build_feature_only_allows_explicit_fallback() {
    let mut hw = HardwareConfig {
        accelerator: AcceleratorKind::MiGraphX,
        graceful_cpu_fallback: false,
        ..HardwareConfig::default()
    };
    let error = build_session(Path::new("unused.onnx"), &hw, 1)
        .unwrap_err()
        .to_string();
    assert!(error.contains("onnx-migraphx"), "{error}");
    hw.graceful_cpu_fallback = true;
    assert!(
        build_execution_providers(&hw, hw.effective_accelerator())
            .unwrap()
            .is_empty()
    );
}
