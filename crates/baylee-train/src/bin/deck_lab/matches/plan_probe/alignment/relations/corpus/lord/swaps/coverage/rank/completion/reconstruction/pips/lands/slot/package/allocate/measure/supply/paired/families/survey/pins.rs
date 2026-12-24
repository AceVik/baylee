//! Archived aggregate controls from land-package-01. No individual
//! list identifiers or observed basic-land distributions enter the survey.
use super::{Method, Result, Survey, decomposition, ensure, metrics};
type Totals = (u64, usize, usize);
const ZERO: Totals = (0, 0, 0);
pub(super) fn validate(m: &Method, expected: Totals) -> Result<()> {
    let slots = m.without_fixed.estimate();
    ensure!(
        (
            slots.pooled.1,
            slots.lists as usize,
            slots.families as usize
        ) == expected
            && slots.missing_lists == 0
            && slots.missing_families == 0
    );
    for (_, r) in metrics(m) {
        let e = r.estimate();
        ensure!(
            (e.lists + e.missing_lists) as usize == expected.1
                && (e.families + e.missing_families) as usize == expected.2
                && e.mean.is_some() == (e.pooled.1 > 0)
                && e.mean.is_none_or(|v| (0.0..=1.0).contains(&v))
        );
    }
    decomposition(
        &m.without_fixed,
        &[&m.main_only, &m.leaders_only, &m.both, &m.unobserved],
        false,
    )?;
    decomposition(
        &m.covered_after,
        &[&m.covered_before, &m.newly_covered],
        false,
    )?;
    decomposition(&m.covered_after, &[&m.covered_after, &m.unresolved], true)
}
pub(super) fn check(name: &str, g: &Survey) -> Result<()> {
    let (no_slots, choice, even, frozen, means, menus) = match name {
        "all" => (
            29,
            (14870, 677, 676),
            (6632, 510, 509),
            (766, 423, 422),
            [0.459_768_210_231_684_9, 0.051_622_060_374_595_255],
            vec![
                ((2, 2), 61),
                ((3, 3), 78),
                ((4, 4), 2),
                ((5, 1), 119),
                ((5, 2), 306),
                ((5, 3), 80),
                ((5, 4), 5),
                ((5, 5), 26),
            ],
        ),
        "commander" => (
            19,
            (3941, 155, 155),
            ZERO,
            ZERO,
            [0., 0.],
            vec![((2, 2), 61), ((3, 3), 78), ((4, 4), 2), ((5, 5), 14)],
        ),
        "constructed" => (
            7,
            (9818, 479, 478),
            (6097, 469, 468),
            (726, 396, 395),
            [0.607_705_341_885_904_6, 0.069_900_486_682_314_23],
            vec![
                ((5, 1), 116),
                ((5, 2), 293),
                ((5, 3), 55),
                ((5, 4), 5),
                ((5, 5), 10),
            ],
        ),
        "highlander" => (
            3,
            (1111, 43, 43),
            (535, 41, 41),
            (40, 27, 27),
            [0.472_561_783_608_295_15, 0.034_513_492_536_748_36],
            vec![((5, 1), 3), ((5, 2), 13), ((5, 3), 25), ((5, 5), 2)],
        ),
        "starter_limited" => (0, ZERO, ZERO, ZERO, [0., 0.], vec![]),
        _ => anyhow::bail!("unexpected format"),
    };
    let unsupported = if matches!(name, "all" | "starter_limited") {
        (62, 5, 4)
    } else {
        ZERO
    };
    let (forced, absent) = if matches!(name, "all" | "commander") {
        ((1707, 51, 51), (35, 1, 1))
    } else {
        (ZERO, ZERO)
    };
    ensure!(
        g.unsupported.totals() == unsupported
            && g.empty.totals() == (0, no_slots, no_slots)
            && g.forced.totals() == forced
            && g.choice.totals() == choice
            && g.methods.excluded == no_slots + unsupported.1
    );
    ensure!(g.menus == menus.into_iter().collect());
    let affected = [absent, even, ZERO, frozen];
    for (i, (_, m)) in g.methods().into_iter().enumerate() {
        validate(m, if i == 0 { forced } else { choice })?;
        ensure!(
            g.affected[i].totals() == affected[i] && m.without_fixed.numerator == affected[i].0
        );
        if i > 0 && choice.1 > 0 {
            let reference = [0., means[0], 0., means[1]][i];
            ensure!(
                m.without_fixed
                    .estimate()
                    .mean
                    .is_some_and(|x| (x - reference).abs() < 1e-12)
            );
        }
    }
    Ok(())
}
