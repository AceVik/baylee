use super::super::super::tests::row;
use super::{Metrics, Trial, contextual, references};
use anyhow::Result;
use baylee_core::generated::index::{
    ELVISH_ARCHDRUID, ELVISH_MYSTIC as MYSTIC, FOREST, LLANOWAR_ELVES as ELVES,
    NORWOOD_RANGER as RANGER, SAVANNAH_LIONS, WOODLAND_DRUID as DRUID,
};
use std::collections::BTreeMap;

fn check(actual: Metrics, top1: f64, top5: f64, reciprocal_rank: f64, nll: f64) {
    for (got, expected) in [
        (actual.top1, top1),
        (actual.top5, top5),
        (actual.reciprocal_rank, reciprocal_rank),
        (actual.nll, nll),
    ] {
        assert!(
            (got - expected).abs() < 1e-12,
            "{got} vs {expected} in {actual:?}"
        );
    }
}

#[test]
fn baseline_averages_a_tie_across_the_top_five_boundary() -> Result<()> {
    let options = BTreeMap::from([
        (MYSTIC, 6),
        (RANGER, 5),
        (ELVES, 4),
        (DRUID, 3),
        (FOREST, 3),
        (SAVANNAH_LIONS, 3),
        (ELVISH_ARCHDRUID, 1),
    ]);
    // The three tied names occupy places 4, 5 and 6. Average the three
    // reciprocals, not the ranks, and keep the target's own mass of 3/25.
    for target in [DRUID, FOREST, SAVANNAH_LIONS] {
        let [uniform, frequency] = references(&options, target)?;
        check(uniform, 1.0 / 7.0, 5.0 / 7.0, 363.0 / 980.0, 7_f64.ln());
        check(frequency, 0.0, 2.0 / 3.0, 37.0 / 180.0, (25_f64 / 3.0).ln());
    }
    let [_, last] = references(&options, ELVISH_ARCHDRUID)?;
    check(last, 0.0, 0.0, 1.0 / 7.0, 25_f64.ln());
    Ok(())
}

#[test]
fn baseline_tied_winners_do_not_depend_on_card_indices() -> Result<()> {
    let first = BTreeMap::from([(RANGER, 4), (MYSTIC, 4), (ELVES, 1)]);
    let swapped = BTreeMap::from([(ELVES, 4), (MYSTIC, 1), (RANGER, 4)]);
    let scores = references(&first, MYSTIC)?;
    check(scores[0], 1.0 / 3.0, 1.0, 11.0 / 18.0, 3_f64.ln());
    check(scores[1], 0.5, 1.0, 0.75, (9_f64 / 4.0).ln());
    assert_eq!(scores, references(&first, RANGER)?);
    assert_eq!(scores, references(&swapped, ELVES)?);
    assert_eq!(references(&first, ELVES)?, references(&swapped, MYSTIC)?);
    Ok(())
}

#[test]
fn baseline_equal_counts_share_the_uniform_reference_across_both_cutoffs() -> Result<()> {
    let options = BTreeMap::from([
        (RANGER, 7),
        (MYSTIC, 7),
        (ELVES, 7),
        (DRUID, 7),
        (SAVANNAH_LIONS, 7),
        (ELVISH_ARCHDRUID, 7),
    ]);
    for &target in options.keys() {
        let scores = references(&options, target)?;
        for score in scores {
            check(score, 1.0 / 6.0, 5.0 / 6.0, 49.0 / 120.0, 6_f64.ln());
        }
    }
    Ok(())
}

#[test]
fn baseline_two_options_always_fit_in_top_five() -> Result<()> {
    let options = BTreeMap::from([(RANGER, 3), (DRUID, 1)]);
    let [uniform, winner] = references(&options, RANGER)?;
    let [other, runner_up] = references(&options, DRUID)?;
    assert_eq!(uniform, other);
    check(uniform, 0.5, 1.0, 0.75, 2_f64.ln());
    check(winner, 1.0, 1.0, 1.0, (4_f64 / 3.0).ln());
    check(runner_up, 0.0, 1.0, 0.5, 4_f64.ln());
    Ok(())
}

#[test]
fn baseline_refuses_invalid_support_and_count_overflow() {
    for options in [
        BTreeMap::new(),
        BTreeMap::from([(RANGER, 1)]),
        BTreeMap::from([(MYSTIC, 1), (DRUID, 1)]),
        BTreeMap::from([(RANGER, 0), (DRUID, 1)]),
        BTreeMap::from([(RANGER, 1), (MYSTIC, 0), (DRUID, 2)]),
        BTreeMap::from([(RANGER, 1), (DRUID, usize::MAX)]),
    ] {
        assert!(references(&options, RANGER).is_err(), "{options:?}");
    }
}

#[test]
fn context_shares_ties_and_ignores_donor_frequencies() -> Result<()> {
    let options = BTreeMap::from([(RANGER, 1), (DRUID, 100), (ELVES, 5)]);
    for target in [RANGER, ELVES, DRUID] {
        let deck = row(9, &[ELVISH_ARCHDRUID, target], &[]).0;
        let trial = Trial::Ready {
            options: options.clone(),
            target,
        };
        let zero = contextual(&deck, &trial, [0.0; 2])?;
        let uniform = references(&options, target)?[0];
        check(
            zero,
            uniform.top1,
            uniform.top5,
            uniform.reciprocal_rank,
            uniform.nll,
        );
        let actual = contextual(&deck, &trial, [0.0, 2_f64.ln()])?;
        if target == DRUID {
            check(actual, 0.0, 1.0, 1.0 / 3.0, 5_f64.ln());
            let extreme = contextual(&deck, &trial, [0.0, 1000.0])?;
            check(extreme, 0.0, 1.0, 1.0 / 3.0, 1000.0 + 2_f64.ln());
        } else {
            check(actual, 0.5, 1.0, 0.75, 2.5_f64.ln());
        }
        assert!(contextual(&deck, &trial, [f64::INFINITY, 0.0]).is_err());
        assert!(contextual(&deck, &Trial::Ineligible, [0.0; 2]).is_err());
    }
    Ok(())
}
