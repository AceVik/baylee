use super::{Axis, Features, Group, classify};
use anyhow::Result;

fn axis(known: usize, unknown: usize, hits: Option<&[usize]>) -> Axis {
    Axis {
        known,
        unknown,
        hits: hits.map(<[usize]>::to_vec),
    }
}

fn example(class: usize) -> Axis {
    match class {
        0 => axis(0, 4, None),
        1 => axis(2, 2, Some(&[0, 0, 0])),
        2 => axis(3, 1, Some(&[2, 2, 2])),
        3 => axis(4, 0, Some(&[1, 1, 4])),
        _ => unreachable!(),
    }
}

#[test]
fn context_coverage_preserves_both_axes_and_ignores_option_order() -> Result<()> {
    for outgoing in 0..4 {
        for incoming in 0..4 {
            let mut input = Features {
                outgoing: example(outgoing),
                incoming: example(incoming),
                excluded: 7,
            };
            assert_eq!(classify(&input, 3)?, (outgoing, incoming));
            for axis in [&mut input.outgoing, &mut input.incoming] {
                if let Some(hits) = &mut axis.hits {
                    hits.rotate_left(2);
                }
            }
            assert_eq!(classify(&input, 3)?, (outgoing, incoming));
        }
    }
    let no_partners = Features {
        outgoing: axis(0, 0, None),
        incoming: axis(0, 0, None),
        excluded: 2,
    };
    assert_eq!(classify(&no_partners, 2)?, (0, 0));
    let mixed = Features {
        outgoing: axis(1, 0, Some(&[0, 1])),
        incoming: axis(1, 0, Some(&[1, 1])),
        excluded: 0,
    };
    assert_eq!(classify(&mixed, 2)?, (3, 2));
    Ok(())
}

#[test]
fn context_coverage_rejects_bad_masks_counts_and_dimensions_on_either_axis() {
    for bad in [
        axis(1, 3, None),
        axis(0, 4, Some(&[0, 0, 0])),
        axis(2, 2, Some(&[0, 3, 1])),
        axis(2, 2, Some(&[1, 1])),
        axis(2, 2, Some(&[1, 1, 1, 1])),
        axis(2, 1, Some(&[0, 0, 0])),
    ] {
        let mut input = Features {
            outgoing: bad,
            incoming: example(2),
            excluded: 0,
        };
        assert!(classify(&input, 3).is_err());
        std::mem::swap(&mut input.outgoing, &mut input.incoming);
        assert!(classify(&input, 3).is_err());
    }
    let masked = Features {
        outgoing: example(0),
        incoming: example(0),
        excluded: 0,
    };
    for n in [0, 1] {
        assert!(classify(&masked, n).is_err());
    }
}

#[test]
fn context_coverage_records_cases_lists_and_families_once_per_union() -> Result<()> {
    let rows: [(u64, &[(usize, usize)]); 5] = [
        (7, &[(3, 1), (3, 1), (1, 3), (3, 3), (0, 0)]),
        (7, &[(3, 1), (1, 2)]),
        (8, &[(0, 0), (1, 2)]),
        (9, &[(1, 3), (3, 3)]),
        (10, &[]),
    ];
    for reversed in [false, true] {
        let mut group = Group::default();
        group.record(11, &[])?;
        assert_eq!(group.total.totals(), (0, 0, 0));
        assert_eq!(group.distinct.totals(), (0, 0, 0));
        let mut order = rows;
        if reversed {
            order.reverse();
        }
        for (family, cases) in order {
            let mut cases = cases.to_vec();
            if reversed {
                cases.reverse();
            }
            group.record(family, &cases)?;
        }
        assert_eq!(group.total.totals(), (11, 4, 3));
        // A case with both channels different still counts just once.
        assert_eq!(group.distinct.totals(), (7, 3, 2));
        assert_eq!(group.joint[3][1].totals(), (3, 2, 1));
        assert_eq!(group.joint[1][3].totals(), (2, 2, 2));
        assert_eq!(group.joint[3][3].totals(), (2, 2, 2));
        assert_eq!(group.joint[0][0].totals(), (2, 2, 2));
        assert_eq!(group.joint[1][2].totals(), (2, 2, 2));
        assert_eq!(group.joint[2][1].totals(), (0, 0, 0));
        let sum: usize = group
            .joint
            .iter()
            .flatten()
            .map(|cell| cell.totals().0)
            .sum();
        assert_eq!(sum, group.total.totals().0);
    }
    Ok(())
}
