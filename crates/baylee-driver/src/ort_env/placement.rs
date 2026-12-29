//! Check ORT's graph partition for one G3 lane. A provider can still make
//! its own internal device choices after ORT assigns it a subgraph.

use anyhow::{Context as _, ensure};
use ort::{AsPointer as _, Error, session::Session};
use std::{ffi::CStr, ptr, slice};

/// Require a recorded matrix product on the requested EP and none elsewhere.
/// Enable `session.record_ep_graph_assignment_info` before committing the session.
pub(super) fn check(session: &Session, expected: &str) -> anyhow::Result<()> {
    let mut products = Products {
        expected,
        found: false,
    };
    visit(session, |provider, op| products.record(provider, op))?;
    products.finish()
}

struct Products<'a> {
    expected: &'a str,
    found: bool,
}

impl Products<'_> {
    fn record(&mut self, provider: &str, operator: &str) -> anyhow::Result<()> {
        ensure!(
            !provider.is_empty() && !operator.is_empty(),
            "incomplete ORT node assignment"
        );
        if matrix_product(operator) {
            ensure!(
                provider == self.expected,
                "ORT assigned {operator} to {provider}, expected {}",
                self.expected
            );
            self.found = true;
        }
        Ok(())
    }

    fn finish(&self) -> anyhow::Result<()> {
        ensure!(
            self.found,
            "no matrix product assigned to {}",
            self.expected
        );
        Ok(())
    }
}

// ORT reports operator types after basic optimization, including the nodes
// within compiled subgraphs. Allow shape and metadata work on the host.
fn matrix_product(op: &str) -> bool {
    op.starts_with("MatMul")
        || op.ends_with("MatMul")
        || op.ends_with("Gemm")
        || op.ends_with("Attention")
        || matches!(
            op,
            "FusedMatMulActivation" | "GemmFastGelu" | "GemmFloat8" | "PackedAttentionProjection"
        )
}

fn visit(
    session: &Session,
    mut node: impl FnMut(&str, &str) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let api = ort::api();
    let mut graphs = ptr::null();
    let mut count = 0;
    // SAFETY: The borrowed, committed session owns ORT's immutable assignment
    // records. For each successful API call the output slots receive a pointer
    // array of the reported length or a NUL-terminated string owned by its
    // record. Check status and non-null pointers before reading either. We
    // consume each returned status exactly once and keep all borrows within
    // this visit. The callback cannot retain either string.
    unsafe {
        Error::result_from_status((api.Session_GetEpGraphAssignmentInfo)(
            session.ptr(),
            &raw mut graphs,
            &raw mut count,
        ))
        .context("reading ORT graph assignments")?;
        ensure!(count > 0 && !graphs.is_null(), "no ORT graph assignments");
        for &graph in slice::from_raw_parts(graphs, count) {
            ensure!(!graph.is_null(), "missing ORT subgraph");
            let mut name = ptr::null();
            Error::result_from_status((api.EpAssignedSubgraph_GetEpName)(graph, &raw mut name))?;
            ensure!(!name.is_null(), "missing ORT provider name");
            let provider = CStr::from_ptr(name).to_str()?;
            let mut nodes = ptr::null();
            let mut len = 0;
            Error::result_from_status((api.EpAssignedSubgraph_GetNodes)(
                graph,
                &raw mut nodes,
                &raw mut len,
            ))?;
            ensure!(len > 0 && !nodes.is_null(), "empty ORT subgraph");
            for &assigned in slice::from_raw_parts(nodes, len) {
                ensure!(!assigned.is_null(), "missing ORT node");
                let mut op = ptr::null();
                Error::result_from_status((api.EpAssignedNode_GetOperatorType)(
                    assigned,
                    &raw mut op,
                ))?;
                ensure!(!op.is_null(), "missing ORT operator type");
                node(provider, CStr::from_ptr(op).to_str()?)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Products, Session, check, matrix_product};
    use crate::ort_env::{environment, ort_error};
    use ort::editor::{Graph, Model, Node, ONNX_DOMAIN, Opset};
    use ort::session::builder::AutoDevicePolicy;
    use ort::value::{Outlet, Shape, SymbolicDimensions, TensorElementType, ValueType};

    #[test]
    fn a_single_offloaded_product_cannot_hide_a_host_product() -> anyhow::Result<()> {
        let mut products = Products {
            expected: "gpu",
            found: false,
        };
        products.record("cpu", "Shape")?;
        products.record("gpu", "Gather")?;
        assert!(products.finish().is_err());
        products.record("gpu", "MatMul")?;
        products.record("cpu", "Reshape")?;
        products.finish()?;
        assert!(products.record("cpu", "Gemm").is_err());
        assert!(products.record("other", "FusedMatMul").is_err());
        Ok(())
    }

    #[test]
    fn recognizes_fused_and_quantized_products_without_counting_metadata() {
        for op in [
            "MatMul",
            "MatMulNBits",
            "DynamicQuantizeMatMul",
            "FusedMatMul",
            "FusedMatMulActivation",
            "Gemm",
            "FusedGemm",
            "QGemm",
            "MultiHeadAttention",
            "Attention",
            "GroupQueryAttention",
        ] {
            assert!(matrix_product(op), "{op}");
        }
        for op in [
            "Shape",
            "Gather",
            "Cast",
            "Mul",
            "Reshape",
            "GemmaRotaryEmbedding",
        ] {
            assert!(!matrix_product(op), "{op}");
        }
    }

    fn product() -> ort::Result<Model> {
        let tensor = ValueType::Tensor {
            ty: TensorElementType::Float32,
            shape: Shape::new([2, 2]),
            dimension_symbols: SymbolicDimensions::empty(2),
        };
        let mut graph = Graph::new()?;
        graph.set_inputs([
            Outlet::new("x", tensor.clone()),
            Outlet::new("w", tensor.clone()),
        ])?;
        graph.set_outputs([Outlet::new("y", tensor)])?;
        graph.add_node(Node::new(
            "MatMul",
            ONNX_DOMAIN,
            "product",
            ["x", "w"],
            ["y"],
            [],
        )?)?;
        let mut model = Model::new([Opset::new(ONNX_DOMAIN, 13)?])?;
        model.set_graph(graph)?;
        Ok(model)
    }

    #[test]
    fn recorded_cpu_product_only_qualifies_for_cpu() -> anyhow::Result<()> {
        let builder = Session::builder(environment()?)?
            .with_auto_device(AutoDevicePolicy::PreferCPU)
            .map_err(ort_error)?
            .with_intra_threads(1)
            .map_err(ort_error)?;
        let unrecorded = product()?.into_session(&builder)?;
        assert!(check(&unrecorded, "CPUExecutionProvider").is_err());
        let builder = builder
            .with_config_entry("session.record_ep_graph_assignment_info", "1")
            .map_err(ort_error)?;
        let recorded = product()?.into_session(&builder)?;
        check(&recorded, "CPUExecutionProvider")?;
        let error = check(&recorded, "CUDAExecutionProvider").unwrap_err();
        assert!(
            error.to_string().contains("CPUExecutionProvider"),
            "{error}"
        );
        Ok(())
    }
}
