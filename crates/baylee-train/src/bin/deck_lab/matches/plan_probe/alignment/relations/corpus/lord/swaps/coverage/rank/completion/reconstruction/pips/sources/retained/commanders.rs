//! Printed cost of each leader independently, from the command zone.
//! The caller checks deck shape and leader eligibility. No commander tax,
//! extra costs, simultaneous payments, or claims of actual castability.
use super::super::draws::command_zone;
use super::{
    BASICS, BTreeMap, CardIndex, Coverage, Result, Source, completed, coverage, decklimits, ensure,
    printed_cost,
};

mod extended;

pub(in super::super::super) use extended::leaders_extended;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super::super) enum FirstCast {
    Outside,
    ZeroValue,
    AboveFour {
        value: u32,
        capacity: Coverage,
    },
    Fixed {
        value: u32,
        capacity: Coverage,
        // Full library, 6 + value and 7 + value cards seen.
        counts: [(u128, u128); 2],
    },
}

pub(in super::super::super) fn leaders(
    rest: &BTreeMap<CardIndex, u32>,
    fill: [u32; 5],
    command: &[CardIndex],
) -> Result<BTreeMap<CardIndex, FirstCast>> {
    evaluate(rest, fill, command, |library, lands, fixed, value| {
        if value > 4 {
            return Ok(None);
        }
        command_zone(library, lands, fixed, value).map(Some)
    })
}

fn evaluate(
    rest: &BTreeMap<CardIndex, u32>,
    fill: [u32; 5],
    command: &[CardIndex],
    sample: impl Fn(usize, &[Source], [u8; 6], usize) -> Result<Option<[(u128, u128); 2]>>,
) -> Result<BTreeMap<CardIndex, FirstCast>> {
    ensure!((1..=decklimits::MAX_COMMANDERS).contains(&command.len()));
    let (pool, library) = completed(rest, fill)?;
    let mut rows = BTreeMap::new();
    for &leader in command {
        ensure!(
            !rows.contains_key(&leader) && !BASICS.contains(&leader) && !rest.contains_key(&leader)
        );
        let row = match printed_cost(leader) {
            None => FirstCast::Outside,
            Some((_, 0)) => FirstCast::ZeroValue,
            Some((fixed, value)) => {
                let mv = usize::try_from(value)?;
                let capacity = coverage(&pool.units, fixed, mv)?;
                if let Some(counts) = sample(library, &pool.units, fixed, mv)? {
                    let feasible = matches!(capacity, Coverage::Reserve(_));
                    ensure!(counts.iter().all(|&(hits, _)| (hits > 0) == feasible));
                    FirstCast::Fixed {
                        value,
                        capacity,
                        counts,
                    }
                } else {
                    ensure!(value > 4);
                    FirstCast::AboveFour { value, capacity }
                }
            }
        };
        rows.insert(leader, row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        COMMAND_TOWER, ISAMARU_HOUND_OF_KONDA as WHITE, KARN_SILVER_GOLEM, KRENKO_MOB_BOSS as RED,
        ORNITHOPTER, PLAINS, RHYS_THE_REDEEMED as HYBRID, WASTES,
    };

    // Synthetic cost probes only. The chosen cards need not form a
    // legal partnership. Each one uses the same full library.
    #[test]
    fn two_leaders_use_the_same_population_and_separate_requirements() -> Result<()> {
        let rest = BTreeMap::from([(WASTES, 96), (COMMAND_TOWER, 1)]);
        let fill = [1, 0, 0, 0, 0];
        let result = leaders(&rest, fill, &[WHITE, RED])?;
        assert_eq!(leaders(&rest, fill, &[RED, WHITE])?, result);
        let FirstCast::Fixed {
            value: 1,
            capacity: Coverage::Reserve(0),
            counts,
        } = &result[&WHITE]
        else {
            anyhow::bail!("one white source expected")
        };
        // The only credited white source is one of 98 physical cards.
        for (&(hits, total), k) in counts.iter().zip([7, 8]) {
            assert_eq!(hits * 98, k * total);
        }
        let FirstCast::Fixed {
            value: 4,
            capacity: Coverage::Unknown,
            counts,
        } = &result[&RED]
        else {
            anyhow::bail!("no red sources expected")
        };
        assert!(counts.iter().all(|&(hits, total)| hits == 0 && total > 0));
        Ok(())
    }

    #[test]
    fn single_leader_keeps_99_cards_and_outside_costs_never_map_to_zero_hits() -> Result<()> {
        let rest = BTreeMap::from([(WASTES, 98)]);
        let fill = [1, 0, 0, 0, 0];
        let one = leaders(&rest, fill, &[WHITE])?;
        let FirstCast::Fixed { counts, .. } = &one[&WHITE] else {
            anyhow::bail!("missing white window")
        };
        for (&(hits, total), k) in counts.iter().zip([7, 8]) {
            assert_eq!(hits * 99, k * total);
        }
        let mixed = leaders(&rest, fill, &[HYBRID, WHITE])?;
        assert_eq!(mixed[&HYBRID], FirstCast::Outside);
        assert_eq!(mixed[&WHITE], one[&WHITE]);
        let cases = leaders(&rest, fill, &[ORNITHOPTER, KARN_SILVER_GOLEM])?;
        assert_eq!(cases[&ORNITHOPTER], FirstCast::ZeroValue);
        assert_eq!(
            cases[&KARN_SILVER_GOLEM],
            FirstCast::AboveFour {
                value: 5,
                capacity: Coverage::Reserve(94)
            }
        );
        Ok(())
    }

    #[test]
    fn identical_printed_costs_keep_both_leader_ids() -> Result<()> {
        use baylee_core::generated::index::YOSHIMARU_EVER_FAITHFUL as SECOND;
        let rows = leaders(
            &BTreeMap::from([(WASTES, 97)]),
            [1, 0, 0, 0, 0],
            &[WHITE, SECOND],
        )?;
        assert_eq!(rows.len(), 2);
        assert!(matches!(rows[&WHITE], FirstCast::Fixed { value: 1, .. }));
        assert_eq!(rows[&WHITE], rows[&SECOND]);
        Ok(())
    }

    #[test]
    fn reject_ambiguous_leader_zones() {
        let rest = BTreeMap::from([(WASTES, 98), (WHITE, 1)]);
        for command in [
            &[][..],
            &[RED, RED],
            &[WHITE],
            &[PLAINS],
            &[RED, HYBRID, KARN_SILVER_GOLEM],
        ] {
            assert!(leaders(&rest, [0; 5], command).is_err());
        }
    }
}
