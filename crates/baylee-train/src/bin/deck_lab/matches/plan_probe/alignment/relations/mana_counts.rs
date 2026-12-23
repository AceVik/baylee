use super::Link;

/// Count known mana-value outcomes and positive matches by partner copy.
/// A cast with only unsupported interactions has no observation on this axis.
pub(in crate::matches::plan_probe) fn mana_cast_counts(
    links: &[Link],
    candidates: usize,
) -> Vec<Option<[usize; 2]>> {
    let mut rows = vec![None; candidates];
    for link in links {
        if let Some(matches) = link.mana_cast_counter {
            let row = rows[link.candidate].get_or_insert([0; 2]);
            row[0] += link.copies;
            if matches {
                row[1] += link.copies;
            }
        }
    }
    rows
}

#[test]
fn count_known_casts_without_borrowing_entry_matches() {
    let link = |candidate, partner, copies, mana_cast_counter| Link {
        candidate,
        partner,
        copies,
        shared_type: true,
        entry_counter: Some(true),
        mana_cast_counter,
    };
    let mut links = [
        link(3, 7, 2, Some(true)),
        link(1, 8, 3, Some(false)),
        link(3, 9, 4, None),
        link(4, 9, 4, None),
        link(3, 8, 3, Some(false)),
    ];
    let expected = [None, Some([3, 0]), None, Some([5, 2]), None];
    assert_eq!(mana_cast_counts(&links, 5), expected);
    links.reverse();
    assert_eq!(mana_cast_counts(&links, 5), expected);
}
