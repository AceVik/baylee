//! One-shot package proposals for a fixed number of open slots. The single
//! hidden-card predictor was never fitted to this whole-package task.
use super::super::{
    expand, frozen,
    projection::{Model, rows, score},
};
use super::{
    BASICS, CardIndex, Counts, Package, Result, Slot, decklimits, ensure, formats, prepare, survey,
};

#[cfg(test)]
mod exchanges;
mod measure;

#[derive(Clone, Copy)]
enum Rule {
    Even,
    Pips,
    Frozen,
}

fn masses(slot: &Slot, rule: Rule) -> Result<[f64; 5]> {
    ensure!(slot.features.basics == [0; 5]);
    ensure!((2..=5).contains(&slot.menu.len()));
    let projected = if matches!(rule, Rule::Frozen) {
        let logits = score(rows(slot, Model::Both)?, frozen::BOTH)?.logits;
        let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        logits
            .into_iter()
            .map(|x| (x - max).exp())
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let mut mass = [0.0; 5];
    for (j, &land) in slot.menu.iter().enumerate() {
        ensure!(!slot.menu[..j].contains(&land));
        let i = BASICS
            .iter()
            .position(|&b| b == land)
            .ok_or_else(|| anyhow::anyhow!("unknown land"))?;
        mass[i] = match rule {
            Rule::Even => 1.0,
            Rule::Pips => f64::from(u32::try_from(slot.features.demand[i])?),
            Rule::Frozen => projected[j],
        };
    }
    Ok(mass)
}

/// Largest remainders. Compare numerators on the same denominator so
/// equal integer-pip remainders stay exactly tied. Stable sort keeps WUBRG.
fn apportion(mut mass: [f64; 5], places: u32) -> Result<[u32; 5]> {
    ensure!(places <= decklimits::MAX_CARDS);
    ensure!(mass.iter().all(|&x| x.is_finite() && x >= 0.0));
    if places == 0 {
        return Ok([0; 5]);
    }
    let max = mass.iter().copied().fold(0.0, f64::max);
    ensure!(max > 0.0);
    if max > f64::from(u32::MAX) || max < 1.0 {
        mass = mass.map(|x| x / max);
    }
    let sum: f64 = mass.iter().sum();
    let raw = mass.map(|x| x * f64::from(places));
    let mut counts = raw.map(|x| (x / sum).floor() as u32);
    let mut order: Vec<_> = (0..5).filter(|&i| mass[i] > 0.0).collect();
    let remainder = |i: usize| raw[i] - f64::from(counts[i]) * sum;
    order.sort_by(|&a, &b| remainder(b).total_cmp(&remainder(a)));
    let left = places
        .checked_sub(counts.iter().sum())
        .ok_or_else(|| anyhow::anyhow!("quota overflow"))?;
    let left = usize::try_from(left)?;
    ensure!(left <= order.len());
    for &i in &order[..left] {
        counts[i] += 1;
    }
    ensure!(counts.iter().sum::<u32>() == places);
    Ok(counts)
}

fn propose(
    rest: &Counts,
    places: u32,
    format: &str,
    leaders: &[CardIndex],
    rule: Rule,
) -> Result<Option<[u32; 5]>> {
    let package = prepare(rest, places, format, leaders)?;
    checked_fill(&package, rest, places, format, leaders, rule)
}

fn checked_fill(
    package: &Package,
    rest: &Counts,
    places: u32,
    format: &str,
    leaders: &[CardIndex],
    rule: Rule,
) -> Result<Option<[u32; 5]>> {
    let fill = match package {
        Package::Choice(slot) => apportion(masses(slot, rule)?, places)?,
        Package::Forced(land) => BASICS.map(|b| if b == *land { places } else { 0 }),
        _ => return Ok(None),
    };
    check_shape(rest, places, format, leaders, fill)?;
    Ok(Some(fill))
}

fn check_shape(
    rest: &Counts,
    places: u32,
    format: &str,
    leaders: &[CardIndex],
    fill: [u32; 5],
) -> Result<()> {
    let total = fill.into_iter().try_fold(0, decklimits::copies)?;
    ensure!(total == places);
    let shape = survey::shape(format)?.ok_or_else(|| anyhow::anyhow!("unsupported shape"))?;
    let mut cards = expand(rest)?;
    for (land, n) in BASICS.into_iter().zip(fill) {
        cards.extend(std::iter::repeat_n(land, usize::try_from(n)?));
    }
    // Mixed fills may have constraints that five monochrome trials miss.
    ensure!(
        formats::check(shape, &cards, leaders).is_empty(),
        "mixed package fails shape"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, FOREST, ISLAND, KARN_SILVER_GOLEM, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN,
        NIV_MIZZET_PARUN, SNOW_COVERED_MOUNTAIN, WASTES,
    };

    #[test]
    fn uniform_control_never_evaluates_the_pip_projection() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 1)]);
        let Package::Choice(mut slot) = prepare(&rest, 59, "constructed", &[])? else {
            anyhow::bail!("no menu")
        };
        slot.features.demand.fill(u64::MAX);
        assert!(masses(&slot, Rule::Frozen).is_err());
        assert_eq!(apportion(masses(&slot, Rule::Even)?, 5)?, [1; 5]);
        slot.menu[0] = slot.menu[1];
        assert!(masses(&slot, Rule::Even).is_err());
        Ok(())
    }

    #[test]
    fn zero_inventory_leaves_a_smoothed_pip_ratio() -> Result<()> {
        let rest = Counts::from([
            (COUNTERSPELL, 1),
            (LIGHTNING_BOLT, 2),
            (WASTES, 15),
            (SNOW_COVERED_MOUNTAIN, 18),
        ]);
        let Package::Choice(mut slot) = prepare(&rest, 24, "constructed", &[])? else {
            anyhow::bail!("no menu")
        };
        let observed = masses(&slot, Rule::Frozen)?;
        let direct = [1.0_f64, 3.0, 1.0, 3.0, 1.0].map(|x| x.powf(frozen::BOTH[1]));
        let ratio = |v: [f64; 5]| v.map(|x| x / v.iter().sum::<f64>());
        for (x, y) in ratio(observed).into_iter().zip(ratio(direct)) {
            assert!(x > 0.0 && (x - y).abs() < 1e-12);
        }
        slot.menu.reverse();
        assert_eq!(
            apportion(masses(&slot, Rule::Frozen)?, 24)?,
            [3, 8, 3, 8, 2]
        );
        let hide = |mut full: Counts, rule| {
            let places = BASICS.iter().filter_map(|b| full.remove(b)).sum();
            propose(&full, places, "constructed", &[], rule)
        };
        let mut a = rest.clone();
        a.insert(FOREST, 24);
        let mut b = rest.clone();
        b.extend([(ISLAND, 12), (MOUNTAIN, 12)]);
        for (rule, expected) in [
            (Rule::Even, [5, 5, 5, 5, 4]),
            (Rule::Pips, [0, 12, 0, 12, 0]),
            (Rule::Frozen, [3, 8, 3, 8, 2]),
        ] {
            assert_eq!(hide(a.clone(), rule)?, Some(expected));
            assert_eq!(hide(b.clone(), rule)?, Some(expected));
        }
        Ok(())
    }

    #[test]
    fn final_fill_respects_leaders_and_abstention() -> Result<()> {
        let red = Counts::from([(LIGHTNING_BOLT, 1)]);
        let mixed = Counts::from([(LIGHTNING_BOLT, 1), (COUNTERSPELL, 1), (WASTES, 92)]);
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            assert_eq!(
                propose(&red, 98, "commander", &[KRENKO_MOB_BOSS], rule)?,
                Some([0, 0, 0, 98, 0])
            );
            assert_eq!(
                propose(&mixed, 5, "commander", &[NIV_MIZZET_PARUN], rule)?,
                Some([0, 3, 0, 2, 0])
            );
            assert_eq!(
                propose(&Counts::new(), 99, "commander", &[KARN_SILVER_GOLEM], rule)?,
                None
            );
            assert_eq!(propose(&Counts::new(), 60, "constructed", &[], rule)?, None);
            assert_eq!(
                propose(&mixed, 4, "commander", &[NIV_MIZZET_PARUN], rule)?,
                None
            );
        }
        Ok(())
    }

    #[test]
    fn ties_zero_weights_and_bounds() -> Result<()> {
        assert_eq!(apportion([0.0; 5], 0)?, [0; 5]);
        assert_eq!(apportion([f64::MAX; 5], 249)?, [50, 50, 50, 50, 49]);
        assert_eq!(apportion([1.0; 5], 1)?, [1, 0, 0, 0, 0]);
        assert_eq!(apportion([1.0, 3.0, 0.0, 0.0, 0.0], 2)?, [1, 1, 0, 0, 0]);
        for n in 1..=decklimits::MAX_CARDS {
            assert_eq!(apportion([0.0, 0.0, 0.0, 0.0, 1.0], n)?, [0, 0, 0, 0, n]);
            let split = apportion([0.0, 2.0, 0.0, 1.0, 0.0], n)?;
            assert_eq!(split[1] + split[3], n);
            assert_eq!(split[1], (2 * n + 1) / 3);
        }
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(apportion([bad; 5], 1).is_err());
        }
        assert!(apportion([1.0; 5], 251).is_err());
        Ok(())
    }
}
