//! Descriptive counts only. Candidates and rejected exchanges can
//! coexist on one list. No method or exchange is selected here.
use super::super::super::super::super::super::super::decision::Zone::{Command, Main};
use super::{Causes, Hits, Reason, Result, Summary, ensure};
use Reason::*;
use std::fmt::Write;

const REASONS: [(Reason, &str); 9] = [
    (IncompleteCommand, "incomplete_command"),
    (UnknownMainReserve, "unknown_main_reserve"),
    (NoCommandWindowGain, "no_command_window_gain"),
    (ReserveLoss(Command), "command_reserve_loss"),
    (WindowLoss(Command), "command_window_loss"),
    (WithinCardConflict(Command), "command_within_card_conflict"),
    (ReserveLoss(Main), "main_reserve_loss"),
    (WindowLoss(Main), "main_window_loss"),
    (WithinCardConflict(Main), "main_within_card_conflict"),
];

impl Hits {
    fn totals(&self) -> (usize, u64, usize, usize) {
        let (slots, lists, families) = self.affected.totals();
        (self.swaps, slots, lists, families)
    }
}

impl Summary {
    pub(in super::super) fn render(&self) -> Result<String> {
        // Fixed denominators from commander-windows-01-d70a252d75.log.
        let all = self.all.totals();
        let empty = self.abstained.totals();
        let forced = self.forced.totals();
        let choice = self.choices.totals();
        ensure!(all == (5648, 225, 225) && empty == (0, 19, 19));
        ensure!(forced == (1707, 51, 51) && choice == (3941, 155, 155));
        let methods = [
            ("even", &self.even),
            ("pips", &self.pips),
            ("frozen", &self.frozen),
        ];
        for (_, m) in methods {
            ensure!(m.total.affected.totals() == choice && m.total.swaps >= choice.1);
            ensure!(m.candidates.swaps.checked_add(m.rejected.swaps) == Some(m.total.swaps));
            ensure!(
                m.by_reason
                    .keys()
                    .all(|r| REASONS.iter().any(|(reason, _)| r == reason))
            );
        }

        let mut out = String::from(
            "commander_decisions partition=learn cohort=(open_slots,lists,distinct_families) hits=(swaps,open_slots_in_lists,lists,distinct_families) denominator=choice overlap=allowed selection=none\n",
        );
        writeln!(
            out,
            "commander_decisions all={all:?} empty={empty:?} forced={forced:?} choice={choice:?}"
        )?;
        let zero = Causes::default();
        for (rule, method) in methods {
            writeln!(
                out,
                "commander_decisions {rule} total={:?} candidates={:?} rejected={:?}",
                method.total.totals(),
                method.candidates.totals(),
                method.rejected.totals()
            )?;
            for (reason, label) in REASONS {
                let hits = method.by_reason.get(&reason).unwrap_or(&zero);
                writeln!(
                    out,
                    "commander_decisions {rule} reason={label} any={:?} alone={:?} overlapping={:?}",
                    hits.any.totals(),
                    hits.alone.totals(),
                    hits.overlapping.totals()
                )?;
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_partial_report_or_unchecked_method_denominator() {
        let mut summary = Summary::default();
        assert!(summary.render().is_err());
        for family in 0..225 {
            let (places, group) = match family {
                0..19 => (0, &mut summary.abstained),
                19..70 => (33 + u32::from(family < 43), &mut summary.forced),
                _ => (25 + u32::from(family < 136), &mut summary.choices),
            };
            group.add(family, places);
            summary.all.add(family, places);
            if family >= 70 {
                for method in [&mut summary.even, &mut summary.pips, &mut summary.frozen] {
                    for hits in [&mut method.total, &mut method.candidates] {
                        hits.affected.add(family, places);
                        hits.swaps += 2;
                    }
                }
            }
        }
        let text = summary.render().unwrap();
        assert_eq!(text, summary.render().unwrap());
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 32);
        for (index, rule) in ["even", "pips", "frozen"].into_iter().enumerate() {
            let start = 2 + 10 * index;
            assert_eq!(
                lines[start],
                format!(
                    "commander_decisions {rule} total=(310, 3941, 155, 155) candidates=(310, 3941, 155, 155) rejected=(0, 0, 0, 0)"
                )
            );
            for (i, (_, label)) in REASONS.iter().enumerate() {
                let line = lines[start + i + 1];
                assert!(line.starts_with(&format!("commander_decisions {rule} reason={label} ")));
                assert_eq!(line.matches("=(0, 0, 0, 0)").count(), 3);
            }
        }
        summary.frozen.total.affected.add(0, 1);
        assert!(summary.render().is_err());
    }
}
