//! Center in WUBRG order over the offered alternatives only.
pub(super) use super::super::super::super::context::projection::score;
use super::{BASICS, Main, Result, Slot, ensure};
mod fixture;

#[derive(Clone, Copy)]
pub(super) enum Model {
    Remaining,
    Both,
}

pub(super) fn rows(slot: &Slot, model: Model) -> Result<Vec<[f64; 2]>> {
    let n = slot.menu.len();
    ensure!((2..=5).contains(&n));
    let mut values = [[0.0; 2]; 5];
    let mut indices = Vec::new();
    for land in &slot.menu {
        let i = BASICS
            .iter()
            .position(|x| x == land)
            .ok_or_else(|| anyhow::anyhow!("unknown basic"))?;
        ensure!(!indices.contains(&i));
        indices.push(i);
        values[i][0] = f64::from(slot.features.basics[i]).ln_1p();
        if matches!(model, Model::Both) {
            values[i][1] = f64::from(u32::try_from(slot.features.demand[i])?).ln_1p();
        }
    }
    for j in 0..2 {
        let mean = values.iter().map(|x| x[j]).sum::<f64>() / f64::from(u32::try_from(n)?);
        for i in &indices {
            values[*i][j] -= mean;
        }
    }
    Ok(indices.into_iter().map(|i| values[i]).collect())
}

#[test]
fn omitted_colors_and_mask_cannot_influence_scores() -> Result<()> {
    let mut slot = Slot {
        menu: BASICS[..2].to_vec(),
        features: Main {
            basics: [3, 0, 9, 8, 7],
            demand: [0, 3, 7, 8, 9, 10],
            ..Main::default()
        },
    };
    let x = rows(&slot, Model::Both)?;
    let l = std::f64::consts::LN_2;
    let p = score(&x, [2.0, 1.0])?;
    assert!((p.logits[0] - l).abs() < 1e-14 && (p.logits[1] + l).abs() < 1e-14);
    slot.menu.reverse();
    slot.features.demand[2..].fill(u64::MAX);
    slot.features.basics[2..].fill(0);
    assert_eq!(rows(&slot, Model::Both)?, [x[1], x[0]]);
    slot.features.demand.fill(u64::MAX);
    let reduced = rows(&slot, Model::Remaining)?;
    let r = score(&reduced, [1.0, f64::MAX])?;
    assert_eq!(r.loss(0)?.1[1].to_bits(), 0);
    assert_eq!(r.logits, score(&reduced, [1.0, 0.0])?.logits);
    Ok(())
}

#[test]
fn keep_zero_counts_but_reject_ambiguous_menus() -> Result<()> {
    let mut slot = Slot {
        features: Main::default(),
        menu: BASICS.to_vec(),
    };
    assert_eq!(rows(&slot, Model::Both)?, [[0.0; 2]; 5]);
    for menu in [
        vec![BASICS[0]],
        vec![BASICS[0]; 2],
        vec![BASICS[0], baylee_core::generated::index::NORWOOD_RANGER],
    ] {
        slot.menu = menu;
        assert!(rows(&slot, Model::Both).is_err());
    }
    Ok(())
}
