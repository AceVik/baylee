//! All same-donor comparisons in proposal order. The baseline is the
//! rule's complete proposal, never the hidden historical allocation.
use super::super::super::super::{BASICS, check_shape};
use super::{CardIndex, Cases, Controls, Counts, Result, Rule, cases, ensure, tally::pair_count};
use std::collections::BTreeMap;

mod comparison;

#[derive(Debug, PartialEq, Eq)]
struct Trio {
    donor: CardIndex,
    gain_target: CardIndex,
    control_target: CardIndex,
    baseline: Counts,
    gain: Counts,
    control: Counts,
}

fn trios(
    rest: &Counts,
    places: u32,
    format: &str,
    leaders: &[CardIndex],
    rule: Rule,
) -> Result<Vec<Trio>> {
    let checked = cases(rest, places, format, leaders, rule)?;
    materialize(rest, places, format, leaders, &checked)
}

fn materialize(
    rest: &Counts,
    places: u32,
    format: &str,
    leaders: &[CardIndex],
    checked: &Cases,
) -> Result<Vec<Trio>> {
    // Validate identities, one-copy deltas and donor menus before emitting
    // any decks. A gain or neutral control can occur in several pairs.
    let n = pair_count(checked)?;
    let Cases::Choices {
        original,
        candidates,
    } = checked
    else {
        return Ok(Vec::new());
    };
    if n == 0 {
        return Ok(Vec::new());
    }
    ensure!(BASICS.iter().all(|id| !rest.contains_key(id)));
    let mut decks = BTreeMap::new();
    let mut complete = |fill: [u32; 5]| -> Result<Counts> {
        if let Some(deck) = decks.get(&fill) {
            return Ok(Counts::clone(deck));
        }
        check_shape(rest, places, format, leaders, fill)?;
        let mut deck = rest.clone();
        for (land, copies) in BASICS.into_iter().zip(fill) {
            if copies > 0 {
                deck.insert(land, copies);
            }
        }
        decks.insert(fill, deck.clone());
        Ok(deck)
    };
    let baseline = complete(*original)?;
    let mut out = Vec::with_capacity(n);
    for candidate in candidates {
        let Controls::Matched(controls) = &candidate.controls else {
            continue;
        };
        let gain = complete(candidate.gain.fill)?;
        for control in controls {
            out.push(Trio {
                donor: candidate.gain.removed,
                gain_target: candidate.gain.added,
                control_target: control.added,
                baseline: baseline.clone(),
                gain: gain.clone(),
                control: complete(control.fill)?,
            });
        }
    }
    ensure!(out.len() == n);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::strip_basics;
    use super::*;
    use baylee_core::generated::index::{
        BIRDS_OF_PARADISE, COUNTERSPELL, DELVER_OF_SECRETS, FIREBALL, FOREST, ISLAND,
        KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, PLAINS, SWAMP, SWORDS_TO_PLOWSHARES, WASTES,
    };
    use std::collections::BTreeSet;

    fn rest() -> Counts {
        Counts::from([(LIGHTNING_BOLT, 1), (SWORDS_TO_PLOWSHARES, 1), (WASTES, 53)])
    }

    #[test]
    fn every_pair_in_wubrg_order_uses_the_same_rest_and_one_donor() -> Result<()> {
        let rest = rest();
        let rows = trios(&rest, 5, "constructed", &[], Rule::Even)?;
        let mut expected = Vec::new();
        let unused = [ISLAND, SWAMP, FOREST];
        for donor in unused {
            for target in [PLAINS, MOUNTAIN] {
                for control in unused {
                    if donor != control {
                        expected.push((donor, target, control));
                    }
                }
            }
        }
        let mut seen = BTreeSet::new();
        assert_eq!(rows.len(), 12);
        for (row, key) in rows.iter().zip(expected) {
            assert_eq!((row.donor, row.gain_target, row.control_target), key);
            assert!(seen.insert(key));
            for deck in [&row.baseline, &row.gain, &row.control] {
                assert_eq!(strip_basics(deck)?, (rest.clone(), 5));
                assert_eq!(deck.values().sum::<u32>(), 60);
            }
            for land in BASICS {
                assert_eq!(row.baseline[&land], 1);
                for (target, deck) in [
                    (row.gain_target, &row.gain),
                    (row.control_target, &row.control),
                ] {
                    let copies = deck.get(&land).copied().unwrap_or_default();
                    assert_eq!(
                        copies + u32::from(land == row.donor),
                        1 + u32::from(land == target)
                    );
                    assert_eq!(deck.contains_key(&land), land != row.donor);
                }
            }
        }
        assert_eq!(seen.len(), 12);
        assert!(trios(&rest, 5, "constructed", &[], Rule::Pips)?.is_empty());
        Ok(())
    }

    #[test]
    fn non_pairs_stay_out() -> Result<()> {
        for (rest, places, format, leaders) in [
            (
                Counts::from([(LIGHTNING_BOLT, 1)]),
                98,
                "commander",
                vec![KRENKO_MOB_BOSS],
            ),
            (Counts::from([(FIREBALL, 1)]), 59, "constructed", vec![]),
            (
                Counts::from([(LIGHTNING_BOLT, 1), (DELVER_OF_SECRETS, 1), (WASTES, 53)]),
                5,
                "constructed",
                vec![],
            ),
            (
                Counts::from([
                    (LIGHTNING_BOLT, 1),
                    (SWORDS_TO_PLOWSHARES, 1),
                    (COUNTERSPELL, 1),
                    (BIRDS_OF_PARADISE, 1),
                    (WASTES, 51),
                ]),
                5,
                "constructed",
                vec![],
            ),
        ] {
            assert!(trios(&rest, places, format, &leaders, Rule::Even)?.is_empty());
        }
        Ok(())
    }

    #[test]
    fn malformed_pairs_exhausted_donors_and_bad_shapes_fail_closed() -> Result<()> {
        let rest = rest();
        let fresh = || cases(&rest, 5, "constructed", &[], Rule::Even);
        let build = |input: &Cases| materialize(&rest, 5, "constructed", &[], input);
        let valid = fresh()?;
        assert!(materialize(&rest, 5, "highlander", &[], &valid).is_err());
        assert!(materialize(&rest, 4, "constructed", &[], &valid).is_err());
        for fault in 0..6 {
            let mut input = fresh()?;
            let Cases::Choices {
                original,
                candidates,
            } = &mut input
            else {
                anyhow::bail!("missing proposals")
            };
            let gain = candidates[0].gain;
            let Controls::Matched(swaps) = &mut candidates[0].controls else {
                anyhow::bail!("missing controls")
            };
            match fault {
                0 => swaps.push(swaps[0]),
                1 => swaps[0] = gain,
                2 => swaps[0].fill = gain.fill,
                3 => swaps[0].removed = WASTES,
                4 => *original = [2, 0, 1, 1, 1],
                _ => {
                    // A valid exchange on its own, but from a different donor.
                    assert_eq!(swaps[0].added, SWAMP);
                    swaps[0].removed = FOREST;
                    swaps[0].fill = [1, 1, 2, 1, 0];
                }
            }
            assert!(build(&input).is_err());
        }
        Ok(())
    }
}
