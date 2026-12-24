//! Report only after matching the full cohort and the previously recorded
//! within-card unions. The individual directions can overlap.
use super::{Result, Summary, ensure};
use std::fmt::Write;

const COLUMNS: [&str; 8] = [
    "any_conflict",
    "earlier_later_any",
    "earlier_gain_later_loss",
    "earlier_loss_later_gain",
    "reserve_gain_earlier_loss",
    "reserve_loss_earlier_gain",
    "reserve_gain_later_loss",
    "reserve_loss_later_gain",
];

impl Summary {
    pub(in super::super) fn render(&self) -> Result<String> {
        let all = self.all.totals();
        let empty = self.abstained.totals();
        let forced = self.forced.totals();
        let choice = self.choices.totals();
        ensure!(all == (5648, 225, 225) && empty == (0, 19, 19));
        ensure!(forced == (1707, 51, 51) && choice == (3941, 155, 155));
        let methods = [
            ("even", &self.even, (76, 3, 3)),
            ("pips", &self.pips, (101, 4, 4)),
            ("frozen", &self.frozen, (101, 4, 4)),
        ];
        for (rule, method, main) in methods {
            method.check(&self.choices)?;
            ensure!(method.single.choices.totals() == self.even.single.choices.totals());
            ensure!(method.partners.choices.totals() == self.even.partners.choices.totals());
            ensure!(
                method.combined.main.totals()[0] == main,
                "{rule} main union changed"
            );
            ensure!(
                method.combined.command.totals()[0] == (26, 1, 1),
                "{rule} leader union changed"
            );
        }

        let mut output = String::from(
            "commander_windows tuples=(open_slots_in_lists,lists,distinct_families) denominator=choice coverage=all_leaders_together overlap=allowed\n",
        );
        writeln!(
            output,
            "commander_windows all={all:?} empty={empty:?} forced={forced:?} choice={choice:?}"
        )?;
        for (rule, method, _) in methods {
            for (name, group) in [
                ("combined", &method.combined),
                ("single", &method.single),
                ("partners", &method.partners),
            ] {
                let prefix = format!("commander_windows {rule} {name}");
                writeln!(
                    output,
                    "{prefix} choice={:?} known_static_some_swap={:?} known_static_every_swap={:?} both_windows_some_swap={:?} both_windows_every_swap={:?}",
                    group.choices.totals(),
                    group.known_static.some_swap.totals(),
                    group.known_static.every_swap.totals(),
                    group.both_windows.some_swap.totals(),
                    group.both_windows.every_swap.totals()
                )?;
                for (zone, signals) in [("main", &group.main), ("command", &group.command)] {
                    write!(output, "{prefix} {zone}")?;
                    for (label, totals) in COLUMNS.into_iter().zip(signals.totals()) {
                        write!(output, " {label}={totals:?}")?;
                    }
                    output.push('\n');
                }
            }
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::super::{Axis, Signals};
    use super::super::super::super::Paired;
    use super::super::{BTreeMap, Bounds, Kind, List, Registered, summarize};
    use super::*;

    // Invented rows with the same marginal counts. No identities or
    // observations are read from the learning lists.
    fn fixture() -> BTreeMap<String, Registered> {
        let mut rows = BTreeMap::new();
        for i in 0..225 {
            let (kind, places) = match i {
                0..19 => (Kind::Abstained, 0),
                19..70 => (Kind::Forced, 33 + u32::from(i < 43)),
                _ => (
                    Kind::Choice,
                    25 + u32::from(i == 70 || (74..139).contains(&i)),
                ),
            };
            let proposal = |last| match kind {
                Kind::Abstained => List::Abstained,
                Kind::Forced => List::Forced([0, 0, 0, places, 0]),
                Kind::Choice => {
                    let mut main = Signals::default();
                    let mut command = Signals::default();
                    if i <= last {
                        main.gain_then_loss
                            .extend([Axis::EarlierLater, Axis::ReserveEarlier]);
                    }
                    if i == 70 {
                        command.loss_then_gain.insert(Axis::ReserveLater);
                    }
                    List::Choice {
                        leaders: if i == 70 { 1 } else { 2 },
                        known_static: Bounds::new(1),
                        both_windows: Bounds::new(1),
                        main,
                        command,
                    }
                }
            };
            rows.insert(
                i.to_string(),
                Registered {
                    family: i,
                    places,
                    kind,
                    methods: Paired {
                        even: proposal(72),
                        pips: proposal(73),
                        frozen: proposal(73),
                    },
                },
            );
        }
        rows
    }

    #[test]
    fn stable_order_and_explicit_empty_direction_columns() -> Result<()> {
        let s = summarize(&fixture())?;
        let text = s.render()?;
        assert_eq!(text, s.render()?);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 29);
        assert!(lines[2].starts_with("commander_windows even combined choice=(3941, 155, 155)"));
        assert!(lines[3].contains("main any_conflict=(76, 3, 3) earlier_later_any=(76, 3, 3)"));
        assert!(lines[4].ends_with("reserve_loss_later_gain=(26, 1, 1)"));
        assert!(lines[5].contains("single choice=(26, 1, 1)"));
        assert!(lines[8].contains("partners choice=(3915, 154, 154)"));
        assert_eq!(lines[10].matches("=(0, 0, 0)").count(), 8);
        assert!(
            lines[12].starts_with("commander_windows pips combined main any_conflict=(101, 4, 4)")
        );
        assert!(
            lines[21]
                .starts_with("commander_windows frozen combined main any_conflict=(101, 4, 4)")
        );
        Ok(())
    }

    #[test]
    fn reject_incomplete_or_drifted_counts_even_when_groups_still_balance() -> Result<()> {
        let mut rows = fixture();
        rows.remove("0");
        assert!(summarize(&rows)?.render().is_err());
        for main_zone in [true, false] {
            let mut rows = fixture();
            let List::Choice { main, command, .. } = &mut rows.get_mut("70").unwrap().methods.pips
            else {
                anyhow::bail!("missing synthetic choice")
            };
            if main_zone {
                *main = Signals::default();
            } else {
                *command = Signals::default();
            }
            assert!(summarize(&rows)?.render().is_err());
        }
        Ok(())
    }
}
