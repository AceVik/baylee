//! Replace one ordinary basic at a time. Only the stripped main
//! and the rule's own proposal are visible. This checks training shapes,
//! not current set or ban list legality.
use super::measure::groups::{Count, LEARNING_TOTALS, partition, strip_basics};
use super::{
    BASICS, CardIndex, Counts, Package, Result, Rule, check_shape, checked_fill, ensure, prepare,
};

mod impact;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Exchange {
    removed: CardIndex,
    added: CardIndex,
    fill: [u32; 5],
}

#[derive(Debug, PartialEq, Eq)]
struct Neighborhood {
    original: [u32; 5],
    alternatives: Vec<Exchange>,
}

fn generate(
    rest: &Counts,
    places: u32,
    format: &str,
    leaders: &[CardIndex],
    rule: Rule,
) -> Result<Option<Neighborhood>> {
    let package = prepare(rest, places, format, leaders)?;
    let Some(original) = checked_fill(&package, rest, places, format, leaders, rule)? else {
        return Ok(None);
    };
    let menu = match &package {
        Package::Choice(slot) => slot.menu.as_slice(),
        Package::Forced(land) => std::slice::from_ref(land),
        _ => anyhow::bail!("unexpected proposal for excluded list"),
    };
    let mut alternatives = Vec::new();
    // Enumerate names in WUBRG order. Copies of the same name are interchangeable.
    for (from, removed) in BASICS.into_iter().enumerate() {
        if original[from] == 0 {
            continue;
        }
        ensure!(menu.contains(&removed));
        for (to, added) in BASICS.into_iter().enumerate() {
            if from == to || !menu.contains(&added) {
                continue;
            }
            let mut fill = original;
            fill[from] -= 1;
            fill[to] += 1;
            check_shape(rest, places, format, leaders, fill)?;
            alternatives.push(Exchange {
                removed,
                added,
                fill,
            });
        }
    }
    Ok(Some(Neighborhood {
        original,
        alternatives,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, FOREST, ISLAND, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, NIV_MIZZET_PARUN,
        PLAINS, SNOW_COVERED_MOUNTAIN, TOLABOW_LOCH_RASCAL, WASTES,
    };
    use std::collections::BTreeSet;

    #[test]
    fn all_and_only_distance_two_packages() -> Result<()> {
        let rest = Counts::from([
            (COUNTERSPELL, 1),
            (LIGHTNING_BOLT, 2),
            (SNOW_COVERED_MOUNTAIN, 18),
            (WASTES, 34),
        ]);
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            let neighbors = generate(&rest, 5, "constructed", &[], rule)?.unwrap();
            let original = neighbors.original;
            assert_eq!(
                original,
                super::super::propose(&rest, 5, "constructed", &[], rule)?.unwrap()
            );
            // Independent enumeration of every composition of five slots.
            let mut expected = BTreeSet::new();
            for w in 0..=5 {
                for u in 0..=5 - w {
                    for b in 0..=5 - w - u {
                        for r in 0..=5 - w - u - b {
                            let fill = [w, u, b, r, 5 - w - u - b - r];
                            if original
                                .into_iter()
                                .zip(fill)
                                .map(|(x, y)| x.abs_diff(y))
                                .sum::<u32>()
                                == 2
                            {
                                expected.insert(fill);
                            }
                        }
                    }
                }
            }
            let actual: BTreeSet<_> = neighbors.alternatives.iter().map(|x| x.fill).collect();
            assert_eq!(actual, expected);
            assert_eq!(actual.len(), neighbors.alternatives.len());
            assert_eq!(
                actual.len(),
                4 * original.iter().filter(|&&n| n > 0).count()
            );
            for swap in &neighbors.alternatives {
                for (i, land) in BASICS.into_iter().enumerate() {
                    assert_eq!(
                        swap.fill[i] + u32::from(land == swap.removed),
                        original[i] + u32::from(land == swap.added)
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn commander_menu_includes_exceptions_without_an_extra_color_filter() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1)]);
        let options = |leader| generate(&rest, 98, "commander", &[leader], Rule::Pips);
        let ordinary = options(NIV_MIZZET_PARUN)?.unwrap();
        assert_eq!(ordinary.original, [0, 98, 0, 0, 0]);
        assert_eq!(
            ordinary.alternatives,
            [Exchange {
                removed: ISLAND,
                added: MOUNTAIN,
                fill: [0, 97, 0, 1, 0]
            }]
        );
        let special = options(TOLABOW_LOCH_RASCAL)?.unwrap();
        assert_eq!(special.original, ordinary.original);
        assert_eq!(special.alternatives.len(), 4);
        assert_eq!(special.alternatives[0].added, PLAINS);
        assert_eq!(special.alternatives[3].added, FOREST);
        assert!(options(KRENKO_MOB_BOSS)?.is_none());
        Ok(())
    }

    #[test]
    fn forced_is_distinct_from_abstention_and_bad_input() -> Result<()> {
        let rest = Counts::from([(LIGHTNING_BOLT, 1)]);
        let forced = generate(&rest, 98, "commander", &[KRENKO_MOB_BOSS], Rule::Frozen)?.unwrap();
        assert_eq!(forced.original, [0, 0, 0, 98, 0]);
        assert!(forced.alternatives.is_empty());
        assert!(generate(&Counts::new(), 60, "constructed", &[], Rule::Even)?.is_none());
        assert!(generate(&rest, 98, "highlander", &[], Rule::Pips)?.is_none());
        let full = generate(&rest, 99, "highlander", &[], Rule::Pips)?.unwrap();
        assert_eq!(full.alternatives.len(), 4);
        assert!(
            generate(
                &Counts::from([(ISLAND, 1)]),
                99,
                "highlander",
                &[],
                Rule::Even
            )
            .is_err()
        );
        assert!(check_shape(&rest, 59, "constructed", &[], [u32::MAX; 5]).is_err());
        assert!(check_shape(&rest, 59, "constructed", &[], [12; 5]).is_err());
        assert!(check_shape(&rest, 98, "commander", &[KRENKO_MOB_BOSS], [1, 0, 0, 97, 0]).is_err());
        Ok(())
    }
}
