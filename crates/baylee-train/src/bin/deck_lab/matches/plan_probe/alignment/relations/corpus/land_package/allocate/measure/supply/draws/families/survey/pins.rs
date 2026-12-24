//! Counts from land-package-01 and supply-01, fixed before the new survey.
use super::{Cohort, Costs, Result, Survey, ensure};

type Population = (u64, usize, usize);

pub(super) fn validate<const N: usize>(
    cohort: &Cohort<N>,
    costs: &Costs<N>,
    pop: Population,
) -> Result<()> {
    let all = &cohort.0[0];
    ensure!(
        all.copies <= costs.positive
            && all.copies == cohort.0[1..].iter().map(|m| m.copies).sum::<u64>()
    );
    for metric in &cohort.0 {
        let e = metric.estimate()?;
        ensure!(metric.families.keys().eq(all.families.keys()));
        ensure!(
            usize::try_from(e.lists + e.missing_lists)? == pop.1
                && usize::try_from(e.families + e.missing_families)? == pop.2
        );
        ensure!(e.mean.is_some() == (e.copies > 0) && e.copies >= u64::from(e.lists));
    }
    Ok(())
}

pub(super) fn check(name: &str, g: &Survey) -> Result<()> {
    let (empty, choice, positive, free, outside, before, after, without_fixed) = match name {
        "all" => (
            29,
            (14870, 677, 676),
            25838,
            104,
            7693,
            254,
            [25795, 25822, 25827],
            [6632, 0, 766],
        ),
        "commander" => (
            19,
            (3941, 155, 155),
            8596,
            36,
            2772,
            206,
            [8595, 8594, 8595],
            [0; 3],
        ),
        "constructed" => (
            7,
            (9818, 479, 478),
            14843,
            48,
            4151,
            5,
            [14802, 14830, 14834],
            [6097, 0, 726],
        ),
        "highlander" => (
            3,
            (1111, 43, 43),
            2399,
            20,
            770,
            43,
            [2398; 3],
            [535, 0, 40],
        ),
        "starter_limited" => (0, (0, 0, 0), 0, 0, 0, 0, [0; 3], [0; 3]),
        _ => anyhow::bail!("unexpected cohort"),
    };
    let unsupported = if matches!(name, "all" | "starter_limited") {
        (62, 5, 4)
    } else {
        (0, 0, 0)
    };
    let (forced, only) = if matches!(name, "all" | "commander") {
        (
            (1707, 51, 51),
            Costs {
                positive: 2909,
                free: 23,
                outside: 410,
                before: 0,
                after: [2907],
                without_fixed: [35],
            },
        )
    } else {
        ((0, 0, 0), Costs::default())
    };
    ensure!(
        g.empty.totals() == (0, empty, empty)
            && g.unsupported.totals() == unsupported
            && g.groups.excluded == empty + unsupported.1
    );
    ensure!(g.forced.totals() == forced && g.choice.totals() == choice);
    ensure!(
        g.only == only
            && g.alternatives
                == Costs {
                    positive,
                    free,
                    outside,
                    before,
                    after,
                    without_fixed
                }
    );
    validate(&g.groups.forced, &g.only, forced)?;
    validate(&g.groups.choice, &g.alternatives, choice)
}
