use super::super::super::tests::row;
use super::{Options, Partition, census};
use anyhow::Result;
use baylee_core::generated::index::{
    ELVISH_MYSTIC as MYSTIC, FOREST, LLANOWAR_ELVES as ELVES, NORWOOD_RANGER as RANGER,
    WOODLAND_DRUID as DRUID,
};

#[test]
fn coverage_counts_names_per_list_and_distinct_lists_and_families_per_class() -> Result<()> {
    let mut split = Partition {
        learn: vec![
            row(1, &[RANGER, MYSTIC, FOREST, FOREST], &[]),
            row(1, &[RANGER, RANGER, MYSTIC], &[]),
            row(2, &[RANGER, DRUID], &[]),
            row(3, &[RANGER, MYSTIC, DRUID], &[]),
            row(4, &[RANGER, ELVES], &[]),
        ],
        diagnose: vec![
            row(5, &[RANGER, FOREST], &[]),
            row(5, &[MYSTIC], &[RANGER]),
            row(6, &[ELVES], &[]),
            row(7, &[RANGER], &[ELVES]),
        ],
    };
    split.learn[4].0.format = "constructed".into();
    split.diagnose[3].0.format = "constructed".into();
    for (i, (list, _)) in split
        .learn
        .iter_mut()
        .chain(&mut split.diagnose)
        .enumerate()
    {
        list.deck_hash = format!("synthetic-{i}");
    }

    let groups = census(&split)?;
    assert_eq!(groups.len(), 3);
    let [learn, diagnose] = &groups["all"];
    // Two copies in one list still contribute just one name. Both first
    // lists have ineligible and ready cards, yet share a single family.
    assert_eq!(learn.total.totals(), (12, 5, 4));
    assert_eq!(learn.classes[0].totals(), (2, 2, 1));
    assert_eq!(learn.classes[1].totals(), (2, 1, 1));
    assert_eq!(learn.classes[2].totals(), (3, 1, 1));
    assert_eq!(learn.classes[3].totals(), (5, 3, 2));
    assert_eq!(learn.options.sum, 10);
    assert_eq!(learn.options.min, Some(2));
    assert_eq!(learn.options.max, Some(2));
    assert_eq!(learn.options.bins, [5, 0, 0, 0, 0]);

    assert_eq!(diagnose.total.totals(), (5, 4, 3));
    assert_eq!(diagnose.classes[0].totals(), (1, 1, 1));
    assert_eq!(diagnose.classes[1].totals(), (1, 1, 1));
    assert_eq!(diagnose.classes[2].totals(), (1, 1, 1));
    assert_eq!(diagnose.classes[3].totals(), (2, 2, 1));
    // The second list loses one alternative to its sideboard.
    assert_eq!(diagnose.options.sum, 5);
    assert_eq!(diagnose.options.min, Some(2));
    assert_eq!(diagnose.options.max, Some(3));
    assert_eq!(diagnose.options.bins, [1, 1, 0, 0, 0]);

    let [learn, diagnose] = &groups["commander"];
    assert_eq!(learn.total.totals(), (10, 4, 3));
    assert_eq!(diagnose.total.totals(), (4, 3, 2));
    assert_eq!(learn.classes[1].totals(), (0, 0, 0));
    assert_eq!(diagnose.classes[2].totals(), (0, 0, 0));

    let [learn, diagnose] = &groups["constructed"];
    assert_eq!(learn.total.totals(), (2, 1, 1));
    assert_eq!(learn.classes[1].totals(), (2, 1, 1));
    assert_eq!(diagnose.total.totals(), (1, 1, 1));
    assert_eq!(diagnose.classes[2].totals(), (1, 1, 1));
    for group in [learn, diagnose] {
        assert_eq!(group.classes[3].totals(), (0, 0, 0));
        assert_eq!(group.options.sum, 0);
        assert_eq!(group.options.min, None);
        assert_eq!(group.options.max, None);
        assert_eq!(group.options.bins, [0; 5]);
    }
    Ok(())
}

#[test]
fn coverage_bins_include_the_target_and_reject_incomplete_trials() -> Result<()> {
    let mut options = Options::default();
    assert!(options.record(0).is_err());
    assert!(options.record(1).is_err());
    for n in [11, 5, 6, 21, 20, 2, 10, 3, 32] {
        options.record(n)?;
    }
    assert_eq!(options.bins, [1, 2, 2, 2, 2]);
    assert_eq!(options.sum, 110);
    assert_eq!(options.min, Some(2));
    assert_eq!(options.max, Some(32));
    Ok(())
}
