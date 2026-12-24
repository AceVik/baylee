//! Fixed table for one completed registration. The wildcard marks a
//! marginal, never an additional class. Only exchange counts are additive.
use super::{BTreeSet, Equal, Greater, Hits, Less, Method, N, Relation, Result, Summary, ensure};
use Relation::*;
use std::fmt::Write;

const HEADER: &str = "method\tearlier\tlater\tswaps\topen_slots_in_lists\tlists\tdistinct_families";
const CLASSES: [(Relation, &str); N] = [
    (IncompleteCommand, "incomplete_command"),
    (CommandLoss, "command_loss"),
    (NoCommandGain, "no_command_gain"),
    (NoMainMeasurement, "no_main_measurement"),
    (NoObservedMainLoss, "no_observed_main_loss"),
    (GainAgainstLoss(Less), "gain_below_loss"),
    (GainAgainstLoss(Equal), "gain_equals_loss"),
    (GainAgainstLoss(Greater), "gain_above_loss"),
];

impl Method {
    pub(super) fn check(&self, choices: (u64, usize, usize)) -> Result<()> {
        ensure!(self.total.affected.totals() == choices);
        for hits in std::iter::once(&self.total)
            .chain(&self.earlier)
            .chain(&self.later)
            .chain(self.pairs.iter().flatten())
        {
            let (slots, lists, families) = hits.affected.totals();
            ensure!(families <= lists && lists <= hits.swaps);
            ensure!(slots <= choices.0 && lists <= choices.1 && families <= choices.2);
            ensure!((hits.swaps == 0) == (lists == 0));
            ensure!((lists == 0) == (families == 0) && (lists == 0) == (slots == 0));
        }
        // Check each row and column separately. Transposition can leave
        // both method totals correct while changing a window's meaning.
        for (i, row) in self.pairs.iter().enumerate() {
            ensure!(self.earlier[i].swaps == row.iter().map(|h| h.swaps).sum::<usize>());
            ensure!(self.later[i].swaps == self.pairs.iter().map(|r| r[i].swaps).sum::<usize>());
        }
        ensure!(self.total.swaps == self.earlier.iter().map(|h| h.swaps).sum::<usize>());
        ensure!(self.total.swaps == self.later.iter().map(|h| h.swaps).sum::<usize>());
        Ok(())
    }
}

impl Summary {
    pub(super) fn render(&self) -> Result<String> {
        let mut out = String::from(HEADER);
        out.push('\n');
        let mut write = |name: &str, a: &str, b: &str, swaps: &str, counts: (u64, usize, usize)| {
            let (slots, lists, families) = counts;
            writeln!(
                out,
                "{name}\t{a}\t{b}\t{swaps}\t{slots}\t{lists}\t{families}"
            )
        };
        for (label, count) in [
            ("all", &self.all),
            ("abstained", &self.abstained),
            ("forced", &self.forced),
            ("choice", &self.choices),
        ] {
            write(label, "-", "-", "-", count.totals())?;
        }
        for (name, method) in [
            ("even", &self.even),
            ("pips", &self.pips),
            ("frozen", &self.frozen),
        ] {
            let mut emit = |a: &str, b: &str, hits: &Hits| {
                write(name, a, b, &hits.swaps.to_string(), hits.affected.totals())
            };
            emit("*", "*", &method.total)?;
            for (class, label) in CLASSES {
                emit(label, "*", &method.earlier[class.index()])?;
            }
            for (class, label) in CLASSES {
                emit("*", label, &method.later[class.index()])?;
            }
            for (a, early) in CLASSES {
                for (b, late) in CLASSES {
                    emit(early, late, &method.pairs[a.index()][b.index()])?;
                }
            }
        }
        self.verify_table(&out)?;
        Ok(out)
    }

    fn verify_table(&self, text: &str) -> Result<()> {
        // Read back in fixed positional order, independently of the
        // class-index mapping used by the writer.
        let mut lines = text.lines();
        ensure!(lines.next() == Some(HEADER));
        let mut labels = BTreeSet::new();
        for (i, (class, label)) in CLASSES.into_iter().enumerate() {
            ensure!(class.index() == i && label != "*" && labels.insert(label));
        }
        for (label, count, expected) in [
            ("all", &self.all, (5648, 225, 225)),
            ("abstained", &self.abstained, (0, 19, 19)),
            ("forced", &self.forced, (1707, 51, 51)),
            ("choice", &self.choices, (3941, 155, 155)),
        ] {
            ensure!(count.totals() == expected);
            let (slots, lists, families) = expected;
            let row = format!("{label}\t-\t-\t-\t{slots}\t{lists}\t{families}");
            ensure!(lines.next() == Some(row.as_str()));
        }
        for (name, method) in [
            ("even", &self.even),
            ("pips", &self.pips),
            ("frozen", &self.frozen),
        ] {
            method.check(self.choices.totals())?;
            for index in 0..1 + 2 * N + N * N {
                let (early, late, hits) = if index == 0 {
                    ("*", "*", &method.total)
                } else if index <= N {
                    (CLASSES[index - 1].1, "*", &method.earlier[index - 1])
                } else if index <= 2 * N {
                    let j = index - N - 1;
                    ("*", CLASSES[j].1, &method.later[j])
                } else {
                    let n = index - 1 - 2 * N;
                    (
                        CLASSES[n / N].1,
                        CLASSES[n % N].1,
                        &method.pairs[n / N][n % N],
                    )
                };
                let (slots, lists, families) = hits.affected.totals();
                let row = format!(
                    "{name}\t{early}\t{late}\t{}\t{slots}\t{lists}\t{families}",
                    hits.swaps
                );
                ensure!(
                    lines.next() == Some(row.as_str()),
                    "unexpected {name} row {index}"
                );
            }
        }
        ensure!(lines.next().is_none());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Summary {
        let mut s = Summary::default();
        for family in 0..225 {
            let (slots, group) = match family {
                0..19 => (0, &mut s.abstained),
                19..70 => (33 + u32::from(family < 43), &mut s.forced),
                _ => (25 + u32::from(family < 136), &mut s.choices),
            };
            group.add(family, slots);
            s.all.add(family, slots);
            if family >= 70 {
                let a = (CommandLoss, NoCommandGain);
                let b = (NoCommandGain, CommandLoss);
                s.even.record(family, slots, [a, a, b].into_iter());
                s.pips.record(family, slots, [b].into_iter());
                s.frozen.record(family, slots, [b, a].into_iter());
            }
        }
        s
    }

    #[test]
    fn asymmetric_axes_explicit_zeros_and_all_methods() -> Result<()> {
        let s = fixture();
        let text = s.render()?;
        assert_eq!(text, s.render()?);
        assert_eq!(text.lines().count(), 248);
        for line in [
            "even\t*\t*\t465\t3941\t155\t155",
            "even\tcommand_loss\t*\t310\t3941\t155\t155",
            "even\t*\tcommand_loss\t155\t3941\t155\t155",
            "even\tcommand_loss\tno_command_gain\t310\t3941\t155\t155",
            "even\tno_command_gain\tcommand_loss\t155\t3941\t155\t155",
            "pips\t*\t*\t155\t3941\t155\t155",
            "frozen\t*\t*\t310\t3941\t155\t155",
            "frozen\tgain_above_loss\tgain_above_loss\t0\t0\t0\t0",
        ] {
            assert_eq!(text.lines().filter(|&l| l == line).count(), 1);
        }
        Ok(())
    }

    #[test]
    fn reject_duplicates_omissions_transposition_and_total_drift() -> Result<()> {
        let mut s = fixture();
        let text = s.render()?;
        let mut lines = text.lines().collect::<Vec<_>>();
        lines.swap(7, 15);
        assert!(s.verify_table(&lines.join("\n")).is_err());
        lines.swap(7, 15);
        lines[10] = lines[11];
        assert!(s.verify_table(&lines.join("\n")).is_err());
        assert!(
            s.verify_table(&text.lines().take(247).collect::<Vec<_>>().join("\n"))
                .is_err()
        );
        std::mem::swap(&mut s.even.earlier, &mut s.even.later);
        assert!(s.render().is_err());
        std::mem::swap(&mut s.even.earlier, &mut s.even.later);
        s.frozen.total.swaps += 1;
        assert!(s.render().is_err());
        Ok(())
    }
}
