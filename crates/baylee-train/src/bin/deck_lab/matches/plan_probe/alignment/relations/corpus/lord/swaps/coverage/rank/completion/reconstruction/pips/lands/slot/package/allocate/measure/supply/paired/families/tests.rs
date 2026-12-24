use super::super::{Counts, paired};
use super::*;
use baylee_core::generated::index::{
    AZORIUS_CHARM, COUNTERSPELL, FIREBALL, KARN_SILVER_GOLEM, KENRITH_THE_RETURNED_KING,
    KRENKO_MOB_BOSS, LIGHTNING_BOLT, LINGERING_SOULS, ORNITHOPTER, SNOW_COVERED_MOUNTAIN, SOL_RING,
    THOUGHT_KNOT_SEER, TUNDRA, WASTES,
};

fn check(metric: &Ratio, pooled: (u64, u64), expected: f64) {
    let est = metric.estimate();
    assert_eq!(est.pooled, pooled);
    assert!((est.mean.unwrap() - expected).abs() < 1e-12, "{est:?}");
}

#[test]
fn weight_lists_then_families_instead_of_pooling_slots_or_copies() -> Result<()> {
    let small = Counts::from([
        (TUNDRA, 1),
        (AZORIUS_CHARM, 1),
        (COUNTERSPELL, 1),
        (WASTES, 56),
    ]);
    let large = Counts::from([
        (COUNTERSPELL, 1),
        (LIGHTNING_BOLT, 2),
        (WASTES, 12),
        (SNOW_COVERED_MOUNTAIN, 18),
        (ORNITHOPTER, 1),
        (THOUGHT_KNOT_SEER, 1),
        (SOL_RING, 1),
    ]);
    let other = Counts::from([(COUNTERSPELL, 1), (WASTES, 58)]);
    let mut groups = Cohorts::default();
    for (family, rest, n) in [(7, small, 1), (7, large, 24), (12, other, 1)] {
        groups.add(family, &paired(&rest, n, "constructed", &[])?)?;
    }
    // Family 7 starts at (0/2 + 4/5)/2 and family 12 at 0/1.
    // Even adds (1/2 + 1/5)/2 in family 7, the other two add
    // (2/2 + 1/5)/2. No single basic can cover UU in family 12.
    for (method, missing, share, gain, delta) in [
        (&groups.even, 15, 31. / 48., 2, 7. / 40.),
        (&groups.pips, 0, 0., 3, 3. / 10.),
        (&groups.frozen, 8, 1. / 12., 3, 3. / 10.),
    ] {
        check(&method.without_fixed, (missing, 26), share);
        check(&method.unobserved, (missing, 26), share);
        check(&method.covered_before, (4, 8), 1. / 5.);
        check(&method.newly_covered, (gain, 8), delta);
        check(&method.covered_after, (4 + gain, 8), 1. / 5. + delta);
        check(&method.unresolved, (4 - gain, 8), 4. / 5. - delta);
        let e = method.covered_after.estimate();
        assert_eq!(
            (e.lists, e.families, e.missing_lists, e.missing_families),
            (3, 2, 0, 0)
        );
        assert_eq!((method.free, method.outside), (1, 145));
    }
    assert!(groups.forced.without_fixed.estimate().mean.is_none());
    Ok(())
}

#[test]
fn mixed_family_omits_only_the_missing_spell_rate() -> Result<()> {
    let mut groups = Cohorts::default();
    for (family, card) in [(7, FIREBALL), (7, LIGHTNING_BOLT), (8, WASTES)] {
        let rest = Counts::from([(card, 1)]);
        groups.add(family, &paired(&rest, 98, "commander", &[KRENKO_MOB_BOSS])?)?;
    }
    groups.add(
        9,
        &paired(&Counts::new(), 99, "commander", &[KARN_SILVER_GOLEM])?,
    )?;
    assert_eq!(groups.excluded, 1);
    let forced = &groups.forced;
    check(&forced.without_fixed, (196, 294), 0.75);
    check(&forced.both, (98, 294), 0.25);
    check(&forced.leaders_only, (98, 294), 0.5);
    check(&forced.covered_before, (0, 1), 0.);
    check(&forced.newly_covered, (1, 1), 1.);
    let e = forced.covered_after.estimate();
    assert_eq!(
        (e.lists, e.families, e.missing_lists, e.missing_families),
        (1, 1, 2, 1)
    );
    assert_eq!(groups.even.without_fixed.estimate().lists, 0);
    Ok(())
}

#[test]
fn keep_all_zone_shares_on_the_open_place_denominator() -> Result<()> {
    let mut groups = Cohorts::default();
    let rest = Counts::from([(LINGERING_SOULS, 1), (FIREBALL, 1)]);
    groups.add(
        1,
        &paired(&rest, 97, "commander", &[KENRITH_THE_RETURNED_KING])?,
    )?;
    let even = &groups.even;
    check(&even.without_fixed, (77, 97), 77. / 97.);
    check(&even.both, (38, 97), 38. / 97.);
    check(&even.leaders_only, (39, 97), 39. / 97.);
    check(&even.main_only, (0, 97), 0.);
    check(&even.unobserved, (0, 97), 0.);
    Ok(())
}

#[test]
fn absent_rate_is_never_zero_or_a_phantom_family() -> Result<()> {
    let mut ratio = Ratio::default();
    assert!(ratio.add(7, 1, 0).is_err());
    assert!(ratio.add(8, 3, 2).is_err());
    ratio.add(9, 0, 0)?;
    let est = ratio.estimate();
    assert_eq!(est.pooled, (0, 0));
    assert_eq!(
        (
            est.lists,
            est.families,
            est.missing_lists,
            est.missing_families
        ),
        (0, 0, 1, 1)
    );
    assert!(est.mean.is_none());
    Ok(())
}
