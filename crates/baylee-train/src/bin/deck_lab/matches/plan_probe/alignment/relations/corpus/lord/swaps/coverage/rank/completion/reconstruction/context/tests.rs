use super::super::super::super::{compare, list};
use super::features;
use anyhow::Result;
use baylee_core::generated::index::{
    ELVISH_ARCHDRUID as ARCHDRUID, ELVISH_MYSTIC as MYSTIC, FOREST,
    GENERAL_KUDRO_OF_DRANNITH as KUDRO, NORWOOD_RANGER as RANGER, VETERAN_ARMORSMITH as ARMORSMITH,
    WOODLAND_DRUID as DRUID,
};

#[test]
fn context_changes_with_the_partner_and_counts_physical_copies() -> Result<()> {
    let options = [RANGER, DRUID, MYSTIC];
    let elves = features(&[ARCHDRUID], &options)?;
    let humans = features(&[KUDRO], &options)?;
    assert_eq!(elves.incoming.hits, Some(vec![1, 0, 1]));
    assert_eq!(humans.incoming.hits, Some(vec![0, 1, 0]));
    let mixed = features(&[ARCHDRUID, FOREST, KUDRO, ARCHDRUID], &options)?;
    assert_eq!(mixed.excluded, 1);
    assert_eq!(mixed.incoming.known, 3);
    assert_eq!(mixed.incoming.unknown, 0);
    assert_eq!(mixed.incoming.hits, Some(vec![2, 1, 2]));
    assert_eq!(mixed.outgoing.hits, Some(vec![0, 0, 0]));
    let reordered = features(
        &[KUDRO, ARCHDRUID, ARCHDRUID, FOREST],
        &[DRUID, MYSTIC, RANGER],
    )?;
    assert_eq!(reordered.incoming.hits, Some(vec![1, 2, 2]));
    assert_eq!(reordered.outgoing.hits, mixed.outgoing.hits);
    assert_eq!(reordered.excluded, mixed.excluded);
    Ok(())
}

#[test]
fn context_matches_pair_deltas_on_the_same_known_partners() -> Result<()> {
    // Both orientations, including every pair inside a three-option menu.
    for (rest, options) in [
        (
            vec![ARCHDRUID, KUDRO, ARCHDRUID, FOREST],
            vec![RANGER, DRUID, MYSTIC],
        ),
        (vec![RANGER, DRUID, RANGER, FOREST], vec![KUDRO, ARCHDRUID]),
        (vec![ARCHDRUID, ARMORSMITH], vec![RANGER, DRUID]),
    ] {
        let encoded = features(&rest, &options)?;
        for (i, &first) in options.iter().enumerate() {
            let mut original = rest.clone();
            original.push(first);
            for (j, &second) in options.iter().enumerate() {
                if i == j {
                    continue;
                }
                let pair = compare(&list(&original), rest.len(), first, second)?;
                assert_eq!(encoded.excluded, pair.excluded);
                for (axis, reference) in [
                    (&encoded.incoming, pair.incoming),
                    (&encoded.outgoing, pair.outgoing),
                ] {
                    let hits = axis.hits.as_ref().unwrap();
                    let known = reference.known.unwrap();
                    assert_eq!(axis.unknown, reference.unknown);
                    assert_eq!(axis.known, known.gained + known.lost + known.unchanged);
                    assert_eq!(hits[j] + known.lost, hits[i] + known.gained);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn context_intersects_masks_per_direction_without_imputing_a_miss() -> Result<()> {
    let clean = features(&[RANGER, RANGER], &[ARCHDRUID, KUDRO])?;
    assert_eq!(clean.outgoing.hits, Some(vec![2, 0]));
    // One unsupported source masks the partner for every option in this
    // direction, even the recognized Archdruid. Reverse edges are known.
    let masked = features(&[RANGER, RANGER], &[ARCHDRUID, KUDRO, ARMORSMITH])?;
    assert_eq!(masked.outgoing.unknown, 2);
    assert_eq!(masked.outgoing.known, 0);
    assert!(masked.outgoing.hits.is_none());
    assert_eq!(masked.incoming.known, 2);
    assert_eq!(masked.incoming.unknown, 0);
    assert_eq!(masked.incoming.hits, Some(vec![0, 0, 0]));

    let reverse = features(&[ARMORSMITH, ARMORSMITH], &[RANGER, DRUID])?;
    assert_eq!(reverse.incoming.unknown, 2);
    assert_eq!(reverse.incoming.known, 0);
    assert!(reverse.incoming.hits.is_none());
    assert_eq!(reverse.outgoing.hits, Some(vec![0, 0]));
    let empty = features(&[FOREST], &[RANGER, DRUID])?;
    assert_eq!(empty.excluded, 1);
    for axis in [empty.outgoing, empty.incoming] {
        assert_eq!((axis.known, axis.unknown), (0, 0));
        assert!(axis.hits.is_none());
    }
    Ok(())
}

#[test]
fn context_cannot_identify_the_removed_name_or_its_position() -> Result<()> {
    let options = [RANGER, DRUID, MYSTIC];
    let expected = features(&[KUDRO, ARCHDRUID, ARCHDRUID], &options)?;
    for (mut main, slot) in [
        (vec![RANGER, ARCHDRUID, ARCHDRUID, KUDRO], 0),
        (vec![ARCHDRUID, DRUID, KUDRO, ARCHDRUID], 1),
        (vec![KUDRO, ARCHDRUID, ARCHDRUID, MYSTIC], 3),
    ] {
        let target = main.remove(slot);
        assert!(options.contains(&target));
        let encoded = features(&main, &options)?;
        assert_eq!(encoded.excluded, expected.excluded);
        for (axis, reference) in [
            (&encoded.incoming, &expected.incoming),
            (&encoded.outgoing, &expected.outgoing),
        ] {
            assert_eq!(axis.known, reference.known);
            assert_eq!(axis.unknown, reference.unknown);
            assert_eq!(axis.hits, reference.hits);
        }
    }
    Ok(())
}

#[test]
fn context_rejects_missing_alternatives_duplicates_and_unmasked_options() {
    assert!(features(&[], &[]).is_err());
    assert!(features(&[], &[RANGER]).is_err());
    assert!(features(&[], &[RANGER, DRUID, RANGER]).is_err());
    assert!(features(&[ARCHDRUID, DRUID], &[RANGER, DRUID]).is_err());
}
