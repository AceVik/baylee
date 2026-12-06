//! Verify encoder-specific fixed input widths on every loaded depth graph.
use anyhow::{Context, ensure};
use ort::session::Session;
pub(super) const fn widths(encoder: u32) -> (usize, usize) {
    match encoder {
        9 => (
            crate::features7::ENTITY_FEAT_WIDTH7,
            crate::features9::GLOBAL_FEAT_WIDTH9,
        ),
        11 => (
            crate::features11::ENTITY_FEAT_WIDTH11,
            crate::features7::GLOBAL_FEAT_WIDTH7,
        ),
        7 | 8 | 10 => (
            crate::features7::ENTITY_FEAT_WIDTH7,
            crate::features7::GLOBAL_FEAT_WIDTH7,
        ),
        _ => (
            crate::features4::ENTITY_FEAT_WIDTH,
            crate::features4::GLOBAL_FEAT_WIDTH,
        ),
    }
}
/// The candidate row width an encoder writes.
pub(super) const fn cand_width(encoder: u32) -> usize {
    match encoder {
        11 => crate::features11::CAND_FEAT_WIDTH11,
        _ => crate::features4::CAND_FEAT_WIDTH,
    }
}
pub(super) fn validate(session: &Session, encoder: u32) -> anyhow::Result<()> {
    let width = match encoder {
        7 | 8 | 10 | 11 => 80,
        9 => 82,
        _ => return Ok(()),
    };
    {
        let input = session
            .inputs()
            .iter()
            .find(|input| input.name() == "global_feat")
            .context("Graph lacks global_feat")?;
        let shape = input
            .dtype()
            .tensor_shape()
            .context("global_feat is not a tensor")?;
        ensure!(
            shape.len() == 2 && shape[1] == width,
            "Encoder {encoder} graph global_feat must have fixed width {width}"
        );
        if encoder == 11 {
            for (name, width) in [
                ("entity_feat", crate::features11::ENTITY_FEAT_WIDTH11),
                ("cand_feat", crate::features11::CAND_FEAT_WIDTH11),
            ] {
                let input = session
                    .inputs()
                    .iter()
                    .find(|input| input.name() == name)
                    .with_context(|| format!("Encoder 11 graph lacks {name}"))?;
                let shape = input
                    .dtype()
                    .tensor_shape()
                    .with_context(|| format!("{name} is not a tensor"))?;
                ensure!(
                    shape.len() == 3 && shape[2] == i64::try_from(width)?,
                    "Encoder 11 {name} must have fixed width {width}"
                );
            }
        }
        if encoder == 9 {
            ensure!(
                input.dtype().tensor_type() == Some(ort::value::TensorElementType::Float32),
                "Encoder 9 global_feat must be FP32"
            );
            let entity = session
                .inputs()
                .iter()
                .find(|input| input.name() == "entity_feat")
                .context("Encoder 9 graph lacks entity_feat")?;
            let shape = entity
                .dtype()
                .tensor_shape()
                .context("entity_feat is not a tensor")?;
            ensure!(
                shape.len() == 3 && shape[2] == 128,
                "Encoder 9 entity width remains 128"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn encoder_abi_keeps_entity128_when_global_width_grows() {
        assert_eq!(super::widths(7), (128, 80));
        assert_eq!(super::widths(8), (128, 80));
        assert_eq!(super::widths(9), (128, 82));
        assert_eq!(super::widths(10), (128, 80));
        assert_eq!(super::widths(11), (128 + 41, 80));
        assert_eq!(super::cand_width(10), 48);
        assert_eq!(super::cand_width(11), 53);
    }
}
