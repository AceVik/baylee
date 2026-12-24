//! Keep the identity, zone and observation status of every card. Resolve
//! each pair before comparing any cards in a zone.
use super::{BTreeMap, CardIndex, Contrast, Draws, Effect, opposition::Opposition};

fn zone(rows: &BTreeMap<CardIndex, Effect<Draws>>) -> BTreeMap<CardIndex, Effect<Opposition>> {
    rows.iter()
        .map(|(&id, row)| {
            let result = match *row {
                Effect::Measured { reserve, .. } => Effect::Measured {
                    reserve,
                    draws: row.opposition().expect("measured card has both windows"),
                },
                Effect::StaticOnly(order) => Effect::StaticOnly(order),
                Effect::Unconfirmed => Effect::Unconfirmed,
                Effect::ZeroValue => Effect::ZeroValue,
                Effect::Outside => Effect::Outside,
            };
            (id, result)
        })
        .collect()
}

impl Contrast<Draws> {
    pub(in super::super) fn oppositions(&self) -> Contrast<Opposition> {
        Contrast {
            main: zone(&self.main),
            command: zone(&self.command),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{
        Counts, Result, Rule, assess, compare_windows, conflicts::conflicts, leaders,
    };
    use super::super::{Ordering, opposition::Pair::*};
    use super::*;
    use Ordering::{Equal, Greater, Less};
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, ISLAND, KARN_SILVER_GOLEM as KARN,
        KEDISS_EMBERCLAW_FAMILIAR as KEDISS, LIGHTNING_BOLT as BOLT, MOUNTAIN,
        NIV_MIZZET_PARUN as NIV, ORNITHOPTER, WASTES,
    };

    fn within(rows: &BTreeMap<CardIndex, Effect<Opposition>>) -> bool {
        rows.values()
            .any(|e| matches!(e, Effect::Measured { draws, .. } if draws.any()))
    }

    fn checked(input: Contrast<Draws>) -> Contrast<Opposition> {
        let rows = input.oppositions();
        let old = conflicts(&input.folded());
        assert_eq!(within(&rows.main), old.main.within_card());
        assert_eq!(within(&rows.command), old.command.within_card());
        rows
    }

    #[test]
    fn partners_and_main_spells_move_oppositely_but_each_card_agrees() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let check = |command: &[CardIndex], rule, removed, added| -> Result<_> {
            let report = assess(&rest, 6, "commander", command, rule)?.unwrap();
            let alt = report
                .alternatives
                .iter()
                .find(|a| a.exchange.removed == removed && a.exchange.added == added)
                .unwrap();
            let before = leaders(&rest, report.fill, command)?;
            let input = compare_windows(&rest, 6, command, &report, alt, &before)?;
            Ok((report.fill, alt.exchange.fill, checked(input)))
        };
        let partners = &[ESIOR, KEDISS];
        let forward = check(partners, Rule::Even, MOUNTAIN, ISLAND)?;
        assert_eq!(
            forward,
            check(&[KEDISS, ESIOR], Rule::Even, MOUNTAIN, ISLAND)?
        );
        let back = check(partners, Rule::Pips, ISLAND, MOUNTAIN)?;
        assert_eq!((forward.0, forward.1), (back.1, back.0));
        let agrees = |reserve| Effect::Measured {
            reserve,
            draws: Opposition {
                earlier_later: NoConflict,
                reserve_earlier: NoConflict,
                reserve_later: NoConflict,
            },
        };
        for (row, blue, red) in [(forward.2, Greater, Less), (back.2, Less, Greater)] {
            assert_eq!(row.command[&ESIOR], agrees(blue));
            assert_eq!(row.command[&KEDISS], agrees(red));
            assert_eq!(row.main[&COUNTERSPELL], agrees(blue));
            assert_eq!(row.main[&BOLT], agrees(red));
            assert_eq!(row.main[&WASTES], Effect::Outside);
            assert!(!within(&row.command) && !within(&row.main));
        }
        Ok(())
    }

    #[test]
    fn reversing_a_mixed_observation_preserves_the_card_and_flips_each_conflict() {
        for (up, down, a, b) in [
            (Greater, Less, GainThenLoss, LossThenGain),
            (Less, Greater, LossThenGain, GainThenLoss),
        ] {
            let card = |reserve, earlier, later| Effect::Measured {
                reserve,
                draws: Draws { earlier, later },
            };
            let rows = checked(Contrast {
                main: BTreeMap::from([(BOLT, card(down, up, down))]),
                command: BTreeMap::from([(ESIOR, card(down, down, up))]),
            });
            let pairs = |earlier_later, reserve_earlier, reserve_later| Opposition {
                earlier_later,
                reserve_earlier,
                reserve_later,
            };
            assert_eq!(
                rows.main[&BOLT],
                Effect::Measured {
                    reserve: down,
                    draws: pairs(a, b, NoConflict)
                }
            );
            assert_eq!(
                rows.command[&ESIOR],
                Effect::Measured {
                    reserve: down,
                    draws: pairs(b, NoConflict, b)
                }
            );
        }
    }

    #[test]
    fn no_missing_category_becomes_a_measured_tie() {
        let rows = checked(Contrast {
            main: BTreeMap::from([
                (COUNTERSPELL, Effect::Unconfirmed),
                (WASTES, Effect::Outside),
                (ORNITHOPTER, Effect::ZeroValue),
                (KARN, Effect::StaticOnly(Some(Equal))),
            ]),
            command: BTreeMap::from([(NIV, Effect::StaticOnly(None))]),
        });
        assert_eq!(rows.main[&COUNTERSPELL], Effect::Unconfirmed);
        assert_eq!(rows.main[&WASTES], Effect::Outside);
        assert_eq!(rows.main[&ORNITHOPTER], Effect::ZeroValue);
        assert_eq!(rows.main[&KARN], Effect::StaticOnly(Some(Equal)));
        assert_eq!(rows.command[&NIV], Effect::StaticOnly(None));
    }
}
