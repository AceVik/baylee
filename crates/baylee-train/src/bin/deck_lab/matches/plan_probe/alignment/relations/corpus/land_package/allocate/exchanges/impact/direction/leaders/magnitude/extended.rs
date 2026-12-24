//! Separate exact comparison with the longer commander windows.
//! The starting proposal and every main-deck observation stay fixed.
use super::super::{
    CardIndex, Counts, Rule,
    batch::{Batch, batch_with_command},
    leaders_extended,
};
use super::{Changes, Result, exact};

pub(super) fn extended_batch(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    rule: Rule,
) -> Result<Batch<Changes>> {
    batch_with_command(rest, places, command, rule, exact, leaders_extended)
}

#[cfg(test)]
mod tests {
    use super::super::super::batch::batch_using;
    use super::super::{
        Effect,
        Ordering::{Greater, Less},
    };
    use super::*;
    use baylee_core::generated::index::{
        ALENA_KESSIG_TRAPPER as ALENA, COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR,
        GLACIAN_POWERSTONE_ENGINEER as GLACIAN, ISLAND, KEDISS_EMBERCLAW_FAMILIAR as KEDISS,
        KOMA_COSMOS_SERPENT as KOMA, NICOL_BOLAS as BOLAS, NIV_MIZZET_PARUN as NIV,
        SLIVER_HIVELORD as HIVE, THE_UR_DRAGON as UR, TOLABOW_LOCH_RASCAL as TOLABOW, WASTES,
    };

    #[test]
    fn earlier_costs_and_static_exclusions_reproduce_entire_batches() -> Result<()> {
        for (command, waste) in [
            (&[ESIOR, KEDISS][..], 91),
            (&[TOLABOW][..], 92),
            (&[UR][..], 92),
        ] {
            let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, waste)]);
            for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
                let old = batch_using(&rest, 6, command, rule, exact)?;
                assert!(matches!(old, Batch::Choice { .. }));
                assert_eq!(extended_batch(&rest, 6, command, rule)?, old);
            }
        }
        Ok(())
    }

    #[test]
    fn removing_any_required_basic_loses_exactly_the_subsets_containing_all_of_them() -> Result<()>
    {
        // Even gives exactly one source per required coloured symbol.
        // Every other card except Counterspell supplies a generic unit.
        let choose = |n: u128, k: u128| (1..=k).fold(1, |a, i| a * (n + 1 - i) / i);
        for (leader, value, places, swaps) in [
            (HIVE, 5, 5, 20),
            (NIV, 6, 6, 2),
            (KOMA, 7, 4, 2),
            (BOLAS, 8, 6, 6),
        ] {
            let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, 98 - places)]);
            let Batch::Choice { original, rows } =
                extended_batch(&rest, places, &[leader], Rule::Even)?
            else {
                anyhow::bail!("missing extended exchanges")
            };
            let Batch::Choice {
                original: base,
                rows: prior,
            } = batch_using(&rest, places, &[leader], Rule::Even, exact)?
            else {
                anyhow::bail!("missing earlier exchanges")
            };
            assert_eq!(original, base);
            assert_eq!((rows.len(), prior.len()), (swaps, swaps));
            for ((swap, row), (old_swap, old)) in rows.into_iter().zip(prior) {
                assert_eq!(swap, old_swap);
                assert_eq!(row.main, old.main);
                assert_eq!(old.command[&leader], Effect::StaticOnly(Some(Less)));
                let Effect::Measured {
                    reserve: Less,
                    draws,
                } = &row.command[&leader]
                else {
                    anyhow::bail!("missing loss for {leader:?}")
                };
                let required = u128::from(places);
                for (delta, k) in [(draws.earlier, 6 + value), (draws.later, 7 + value)] {
                    assert_eq!(delta.direction, Less);
                    assert_eq!(delta.possible, choose(99, k));
                    assert_eq!(delta.changed_hits, choose(99 - required, k - required));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn two_extended_partners_move_in_opposite_directions_on_the_same_exchange() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, 95)]);
        let partners = &[GLACIAN, ALENA];
        let batch = extended_batch(&rest, 2, partners, Rule::Even)?;
        assert_eq!(
            batch,
            extended_batch(&rest, 2, &[ALENA, GLACIAN], Rule::Even)?
        );
        let Batch::Choice { rows, .. } = batch else {
            anyhow::bail!("missing partner choices")
        };
        assert_eq!(rows.len(), 2);
        for (swap, row) in rows {
            let blue = if swap.added == ISLAND { Greater } else { Less };
            for (id, sign) in [(GLACIAN, blue), (ALENA, blue.reverse())] {
                let Effect::Measured { draws, .. } = &row.command[&id] else {
                    anyhow::bail!("missing partner measurement")
                };
                assert_eq!(
                    (draws.earlier.direction, draws.later.direction),
                    (sign, sign)
                );
            }
        }
        Ok(())
    }
}
