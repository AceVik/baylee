//! Nested coverage counts only. No options are removed from the menu.
//! The stronger control holds C fixed and allows only colour permutations.
use super::{BTreeMap, Result, ensure};

pub(super) fn contrasts(costs: &[[u8; 6]], values: &[usize]) -> Result<[bool; 2]> {
    ensure!(costs.len() >= 2 && costs.len() == values.len());
    let mut exact = BTreeMap::new();
    let mut by_total = BTreeMap::new();
    let mut by_shape = BTreeMap::new();
    let mut same_total = false;
    let mut color_swap = false;
    for (&cost, &reserve) in costs.iter().zip(values) {
        ensure!(*exact.entry(cost).or_insert(reserve) == reserve);
        let total: usize = cost.into_iter().map(usize::from).sum();
        let mut shape = cost;
        shape[..5].sort_unstable();
        same_total |= *by_total.entry(total).or_insert(reserve) != reserve;
        color_swap |= *by_shape.entry(shape).or_insert(reserve) != reserve;
    }
    ensure!(!color_swap || same_total);
    Ok([same_total, color_swap])
}

#[test]
fn same_total_can_differ_in_shape_or_colorless_cost() -> Result<()> {
    let ww = [2, 0, 0, 0, 0, 0];
    let wu = [1, 1, 0, 0, 0, 0];
    let wc = [1, 0, 0, 0, 0, 1];
    let w = [1, 0, 0, 0, 0, 0];
    assert_eq!(contrasts(&[ww, w], &[0, 1])?, [false, false]);
    assert_eq!(contrasts(&[ww, wu], &[0, 1])?, [true, false]);
    assert_eq!(contrasts(&[wu, wc], &[0, 1])?, [true, false]);
    assert_eq!(contrasts(&[wu, wu], &[0, 0])?, [false, false]);
    assert!(contrasts(&[wu, wu], &[0, 1]).is_err());
    assert!(contrasts(&[wu, w], &[0]).is_err());
    Ok(())
}

#[test]
fn exchanging_sources_reverses_asymmetric_color_demands() -> Result<()> {
    use super::{Coverage, capacity, source};
    use baylee_core::generated::index::{ISLAND, PLAINS};
    let w = source(PLAINS).unwrap();
    let u = source(ISLAND).unwrap();
    let wwu = [2, 1, 0, 0, 0, 0];
    let wuu = [1, 2, 0, 0, 0, 0];
    let costs = [wwu, wuu, wwu];
    for (lands, expected) in [([w, w, w, u, u], [1, 0, 1]), ([w, w, u, u, u], [0, 1, 0])] {
        for (cost, value) in costs.into_iter().zip(expected) {
            assert_eq!(capacity(&lands, cost, 3)?, Coverage::Reserve(value));
        }
        assert_eq!(contrasts(&costs, &expected)?, [true, true]);
    }
    for cost in costs {
        assert_eq!(capacity(&[u, u, w, w], cost, 3)?, Coverage::Reserve(0));
    }
    assert_eq!(contrasts(&costs, &[0; 3])?, [false, false]);
    Ok(())
}
