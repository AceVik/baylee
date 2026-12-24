use super::super::{Axis, Known, compare, list};
use super::{BTreeSet, CardIndex, Choice, Pool, TrainingMain, Zones, contrast};
use anyhow::Result;
use baylee_cards::deckgen::strategy::compute_multiset;
use baylee_core::generated::index::{
    ELVISH_ARCHDRUID, ELVISH_MYSTIC, FOREST, LLANOWAR_ELVES, NORWOOD_RANGER as RANGER,
    SAVANNAH_LIONS, VETERAN_ARMORSMITH, WOODLAND_DRUID,
};

pub(super) fn row(family: u64, main: &[CardIndex], outside: &[CardIndex]) -> (TrainingMain, Zones) {
    let source = TrainingMain {
        format: "commander".into(),
        family,
        deck_hash: "synthetic".into(),
        main: compute_multiset(main, &[]),
        leaders: Vec::new(),
    };
    let zones = Zones {
        occupied: main.iter().chain(outside).copied().collect(),
        outside_main: BTreeSet::from_iter(outside.iter().copied()),
        file_digest: [0; 32],
    };
    (source, zones)
}

#[test]
fn completion_matches_whole_name_first_regardless_of_copy_or_source_order() {
    let (a, _) = row(2, &[LLANOWAR_ELVES, LLANOWAR_ELVES, WOODLAND_DRUID], &[]);
    let (b, _) = row(3, &[ELVISH_MYSTIC], &[]);
    let (target, zones) = row(1, &[RANGER, FOREST], &[]);
    for order in [[&a, &b, &a], [&b, &a, &b]] {
        let mut pool = Pool::default();
        for list in order {
            pool.insert(list);
        }
        // Elvish Mystic has a larger CardIndex than Llanowar Elves.
        assert_eq!(
            pool.choose(&target, &zones, RANGER),
            Choice::Matched(ELVISH_MYSTIC)
        );
    }
}

#[test]
fn completion_filters_family_format_value_color_and_other_zones() {
    let (target, zones) = row(1, &[RANGER, ELVISH_MYSTIC], &[LLANOWAR_ELVES]);
    let (mut foreign, _) = row(2, &[WOODLAND_DRUID], &[]);
    foreign.format = "constructed".into();
    let mut pool = Pool::default();
    pool.insert(&foreign);
    pool.insert(&row(1, &[WOODLAND_DRUID], &[]).0);
    pool.insert(
        &row(
            3,
            &[
                ELVISH_ARCHDRUID,
                SAVANNAH_LIONS,
                LLANOWAR_ELVES,
                ELVISH_MYSTIC,
                FOREST,
            ],
            &[WOODLAND_DRUID],
        )
        .0,
    );
    assert_eq!(pool.choose(&target, &zones, RANGER), Choice::Unmatched);
    pool.insert(&row(4, &[WOODLAND_DRUID], &[]).0);
    assert_eq!(
        pool.choose(&target, &zones, RANGER),
        Choice::Matched(WOODLAND_DRUID)
    );
}

#[test]
fn completion_requires_a_single_main_copy_and_no_outside_copy() {
    let mut pool = Pool::default();
    pool.insert(&row(2, &[WOODLAND_DRUID], &[]).0);
    for (target, zones) in [
        row(1, &[RANGER, RANGER], &[]),
        row(1, &[RANGER], &[RANGER]),
        row(1, &[FOREST], &[RANGER]),
        row(1, &[FOREST], &[]),
    ] {
        assert_eq!(pool.choose(&target, &zones, RANGER), Choice::Ineligible);
    }
    let (target, zones) = row(1, &[FOREST], &[]);
    assert_eq!(pool.choose(&target, &zones, FOREST), Choice::Ineligible);
}

#[test]
fn completion_swaps_options_on_exactly_the_same_remaining_copies() -> Result<()> {
    let mut pool = Pool::default();
    pool.insert(&row(2, &[WOODLAND_DRUID], &[]).0);
    let (observed, zones) = row(
        1,
        &[ELVISH_ARCHDRUID, RANGER, FOREST, ELVISH_ARCHDRUID],
        &[],
    );
    let Choice::Matched(other) = pool.choose(&observed, &zones, RANGER) else {
        anyhow::bail!("missing matching creature");
    };
    let forward = contrast(&observed, RANGER, other)?;
    let mut swapped = observed;
    swapped.main.remove(&RANGER);
    swapped.main.insert(other, 1);
    let reverse = contrast(&swapped, other, RANGER)?;
    let known = |gained, lost, unchanged| Axis {
        known: Some(Known {
            gained,
            lost,
            unchanged,
        }),
        unknown: 0,
    };
    assert_eq!(forward.excluded, 1);
    assert_eq!(reverse.excluded, 1);
    assert_eq!(forward.incoming, known(0, 2, 0));
    assert_eq!(reverse.incoming, known(2, 0, 0));
    assert_eq!(forward.outgoing, known(0, 0, 2));
    assert_eq!(forward.outgoing, reverse.outgoing);
    let reference = list(&[FOREST, ELVISH_ARCHDRUID, ELVISH_ARCHDRUID, other]);
    assert_eq!(forward, compare(&reference, 3, RANGER, other)?);
    assert!(contrast(&swapped, other, FOREST).is_err());
    assert!(contrast(&swapped, ELVISH_ARCHDRUID, RANGER).is_err());
    Ok(())
}

#[test]
fn completion_does_not_replace_an_unknown_relation_with_a_tie() -> Result<()> {
    let (target, _) = row(1, &[RANGER, VETERAN_ARMORSMITH], &[]);
    let input = contrast(&target, RANGER, WOODLAND_DRUID)?;
    assert_eq!(
        input.incoming,
        Axis {
            known: None,
            unknown: 1
        }
    );
    assert_eq!(input.outgoing.known.unwrap().unchanged, 1);
    let (alone, _) = row(1, &[RANGER], &[]);
    let empty = contrast(&alone, RANGER, WOODLAND_DRUID)?;
    assert_eq!(
        empty.incoming,
        Axis {
            known: None,
            unknown: 0
        }
    );
    assert_eq!(empty.incoming, empty.outgoing);
    Ok(())
}
