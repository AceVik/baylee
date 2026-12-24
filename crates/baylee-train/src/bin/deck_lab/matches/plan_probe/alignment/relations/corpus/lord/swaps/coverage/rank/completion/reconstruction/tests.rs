use super::super::{partition::Partition, tests::row};
use super::{Donors, Trial};
use anyhow::Result;
use baylee_core::generated::index::{
    ELVISH_ARCHDRUID, ELVISH_MYSTIC as MYSTIC, FOREST, LLANOWAR_ELVES as ELVES,
    NORWOOD_RANGER as RANGER, SAVANNAH_LIONS, WOODLAND_DRUID as DRUID,
};
use std::collections::BTreeMap;

#[test]
fn reconstruction_changing_the_answer_preserves_the_masked_candidate_set() -> Result<()> {
    let partition = Partition {
        learn: vec![
            row(1, &[RANGER, ELVES, DRUID, MYSTIC], &[]),
            row(2, &[ELVES, DRUID], &[]),
            row(3, &[MYSTIC], &[]),
        ],
        diagnose: vec![
            row(4, &[FOREST, RANGER, ELVISH_ARCHDRUID], &[MYSTIC]),
            row(4, &[DRUID, FOREST, ELVISH_ARCHDRUID], &[MYSTIC]),
            row(4, &[ELVISH_ARCHDRUID, FOREST, ELVES], &[MYSTIC]),
        ],
    };
    let donors = Donors::new(&partition)?;
    for (target, (list, zones)) in [RANGER, DRUID, ELVES].into_iter().zip(&partition.diagnose) {
        assert_eq!(
            donors.trial(list, zones, target)?,
            Trial::Ready {
                options: BTreeMap::from([(RANGER, 1), (DRUID, 2), (ELVES, 2)]),
                target,
            }
        );
    }
    Ok(())
}

#[test]
fn reconstruction_counts_all_options_once_per_learning_family_in_any_order() -> Result<()> {
    let mut foreign = row(4, &[RANGER, MYSTIC, ELVES, DRUID], &[]);
    foreign.0.format = "constructed".into();
    let mut partition = Partition {
        learn: vec![
            row(1, &[RANGER, RANGER, MYSTIC, MYSTIC], &[DRUID]),
            row(1, &[MYSTIC, ELVES], &[]),
            row(2, &[RANGER, ELVES, DRUID], &[]),
            row(3, &[MYSTIC, ELVISH_ARCHDRUID, SAVANNAH_LIONS], &[]),
            foreign,
        ],
        diagnose: vec![
            row(5, &[RANGER, FOREST], &[]),
            row(6, &[RANGER, DRUID], &[]),
        ],
    };
    let expected = Trial::Ready {
        options: BTreeMap::from([(RANGER, 2), (MYSTIC, 2), (ELVES, 2), (DRUID, 1)]),
        target: RANGER,
    };
    for _ in 0..2 {
        let donors = Donors::new(&partition)?;
        let (list, zones) = &partition.diagnose[0];
        assert_eq!(donors.trial(list, zones, RANGER)?, expected);
        partition.learn.reverse();
    }
    Ok(())
}

#[test]
fn reconstruction_removes_the_entire_target_family_from_every_count() -> Result<()> {
    let partition = Partition {
        learn: vec![
            row(1, &[RANGER], &[]),
            row(1, &[RANGER, MYSTIC, ELVES], &[]),
            row(2, &[RANGER, MYSTIC], &[]),
        ],
        diagnose: vec![row(3, &[DRUID], &[])],
    };
    let donors = Donors::new(&partition)?;
    let (list, zones) = &partition.learn[0];
    assert_eq!(
        donors.trial(list, zones, RANGER)?,
        Trial::Ready {
            options: BTreeMap::from([(RANGER, 1), (MYSTIC, 1)]),
            target: RANGER,
        }
    );
    Ok(())
}

#[test]
fn reconstruction_requires_independent_evidence_for_the_observed_card() -> Result<()> {
    let partition = Partition {
        learn: vec![
            row(1, &[RANGER], &[]),
            row(1, &[RANGER, ELVES], &[]),
            row(2, &[MYSTIC], &[RANGER]),
        ],
        diagnose: vec![row(3, &[RANGER, DRUID], &[]), row(4, &[DRUID], &[])],
    };
    let donors = Donors::new(&partition)?;
    for (list, zones, observed) in [
        (&partition.learn[0].0, &partition.learn[0].1, RANGER),
        (&partition.diagnose[1].0, &partition.diagnose[1].1, DRUID),
    ] {
        assert_eq!(donors.trial(list, zones, observed)?, Trial::MissingTarget);
    }
    Ok(())
}

#[test]
fn reconstruction_excludes_every_occupied_zone_except_the_masked_slot() -> Result<()> {
    let mut target = row(2, &[RANGER, MYSTIC], &[ELVES, DRUID]);
    target.0.leaders.push(ELVES);
    let partition = Partition {
        learn: vec![row(1, &[RANGER, MYSTIC, DRUID, ELVES], &[])],
        diagnose: vec![target],
    };
    let donors = Donors::new(&partition)?;
    let (list, zones) = &partition.diagnose[0];
    assert_eq!(donors.trial(list, zones, RANGER)?, Trial::NoAlternative);
    Ok(())
}

#[test]
fn reconstruction_requires_a_single_eligible_copy_in_main_only() -> Result<()> {
    let partition = Partition {
        learn: vec![row(1, &[RANGER, MYSTIC], &[])],
        diagnose: vec![
            row(2, &[RANGER, RANGER], &[]),
            row(3, &[RANGER], &[RANGER]),
            row(4, &[FOREST], &[RANGER]),
            row(5, &[FOREST], &[]),
        ],
    };
    let donors = Donors::new(&partition)?;
    for (list, zones) in &partition.diagnose {
        assert_eq!(donors.trial(list, zones, RANGER)?, Trial::Ineligible);
    }
    let (list, zones) = &partition.diagnose[3];
    assert_eq!(donors.trial(list, zones, FOREST)?, Trial::Ineligible);
    Ok(())
}

#[test]
fn reconstruction_rejects_family_overlap_even_across_formats() {
    let mut foreign = row(1, &[MYSTIC], &[]);
    foreign.0.format = "constructed".into();
    let partition = Partition {
        learn: vec![row(1, &[RANGER], &[])],
        diagnose: vec![foreign],
    };
    assert!(Donors::new(&partition).is_err());
}
