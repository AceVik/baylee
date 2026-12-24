//! Count each completed registration once. Families are distinct within
//! each group and can overlap across groups. Places count open slots.
use super::super::super::Bounds;
use super::{BTreeMap, Count, Kind, List, Registered, Result, ensure};
use std::collections::BTreeSet;

#[derive(Default)]
struct Coverage {
    // All registered leaders observed together on at least one exchange,
    // or on every exchange. These two groups deliberately overlap.
    some_swap: Count,
    every_swap: Count,
}

impl Coverage {
    fn add(&mut self, row: &Registered, leaders: usize, bounds: &Bounds) {
        if bounds.max == leaders {
            self.some_swap.add(row.family, row.places);
        }
        if bounds.min == leaders {
            self.every_swap.add(row.family, row.places);
        }
    }
}

#[derive(Default)]
struct Method {
    known_static: Coverage,
    both_windows: Coverage,
}

impl Method {
    fn add(&mut self, row: &Registered, result: &List) -> Result<()> {
        let List::Choice {
            leaders,
            known_static,
            both_windows,
            ..
        } = result
        else {
            anyhow::bail!("missing choice")
        };
        self.known_static.add(row, *leaders, known_static);
        self.both_windows.add(row, *leaders, both_windows);
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Summary {
    pub(super) all: Count,
    pub(super) abstained: Count,
    pub(super) forced: Count,
    pub(super) choices: Count,
    even: Method,
    pips: Method,
    frozen: Method,
}

pub(super) fn summarize(rows: &BTreeMap<String, Registered>) -> Result<Summary> {
    let mut out = Summary::default();
    for row in rows.values() {
        out.all.add(row.family, row.places);
        let methods = &row.methods;
        match (row.kind, &methods.even) {
            (Kind::Abstained, List::Abstained) if row.places == 0 => {
                ensure!(methods.pips == methods.even && methods.frozen == methods.even);
                out.abstained.add(row.family, row.places);
            }
            (Kind::Forced, List::Forced(_)) => {
                ensure!(methods.pips == methods.even && methods.frozen == methods.even);
                out.forced.add(row.family, row.places);
            }
            (Kind::Choice, List::Choice { leaders, .. }) => {
                methods.check(row.places, *leaders)?;
                out.choices.add(row.family, row.places);
                out.even.add(row, &methods.even)?;
                out.pips.add(row, &methods.pips)?;
                out.frozen.add(row, &methods.frozen)?;
            }
            _ => anyhow::bail!("inconsistent registration"),
        }
    }
    let parts = [&out.abstained, &out.forced, &out.choices];
    let (places, lists, families) = out.all.totals();
    ensure!(places == parts.iter().map(|p| p.totals().0).sum::<u64>());
    ensure!(lists == rows.len() && lists == parts.iter().map(|p| p.totals().1).sum::<usize>());
    ensure!(
        families
            == rows
                .values()
                .map(|r| r.family)
                .collect::<BTreeSet<_>>()
                .len()
    );
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::super::super::super::Signals;
    use super::super::super::Paired;
    use super::*;

    fn choice(places: u32) -> Registered {
        let observed = |static_min, static_max, draw_min, draw_max| List::Choice {
            leaders: 2,
            known_static: Bounds {
                min: static_min,
                max: static_max,
            },
            both_windows: Bounds {
                min: draw_min,
                max: draw_max,
            },
            main: Signals::default(),
            command: Signals::default(),
        };
        Registered {
            family: 7,
            places,
            kind: Kind::Choice,
            methods: Paired {
                even: observed(1, 1, 1, 1),
                pips: observed(1, 2, 1, 2),
                frozen: observed(2, 2, 2, 2),
            },
        }
    }

    #[test]
    fn same_family_can_recur_inside_a_method_and_across_eligibility_groups() -> Result<()> {
        let empty = Registered {
            family: 7,
            places: 0,
            kind: Kind::Abstained,
            methods: Paired {
                even: List::Abstained,
                pips: List::Abstained,
                frozen: List::Abstained,
            },
        };
        let mut rows = BTreeMap::from([
            ("a".into(), choice(6)),
            ("b".into(), choice(8)),
            ("c".into(), empty),
        ]);
        let s = summarize(&rows)?;
        assert_eq!(s.all.totals(), (14, 3, 1));
        assert_eq!(s.abstained.totals(), (0, 1, 1));
        assert_eq!(s.choices.totals(), (14, 2, 1));
        let both = (14, 2, 1);
        let none = (0, 0, 0);
        assert_eq!(s.even.known_static.every_swap.totals(), none);
        assert_eq!(s.even.both_windows.some_swap.totals(), none);
        assert_eq!(s.pips.known_static.some_swap.totals(), both);
        assert_eq!(s.pips.known_static.every_swap.totals(), none);
        assert_eq!(s.pips.both_windows.some_swap.totals(), both);
        assert_eq!(s.pips.both_windows.every_swap.totals(), none);
        assert_eq!(s.frozen.both_windows.every_swap.totals(), both);
        rows.get_mut("b").unwrap().family = 8;
        let s = summarize(&rows)?;
        assert_eq!(s.all.totals(), (14, 3, 2));
        assert_eq!(s.frozen.both_windows.every_swap.totals(), (14, 2, 2));
        rows.get_mut("a").unwrap().kind = Kind::Forced;
        assert!(summarize(&rows).is_err());
        Ok(())
    }

    #[test]
    fn a_static_only_partner_can_never_complete_the_window_denominator() -> Result<()> {
        let mut row = choice(6);
        for result in [
            &mut row.methods.even,
            &mut row.methods.pips,
            &mut row.methods.frozen,
        ] {
            let List::Choice {
                known_static,
                both_windows,
                ..
            } = result
            else {
                anyhow::bail!("missing proposal")
            };
            *known_static = Bounds::new(2);
            *both_windows = Bounds::new(1);
        }
        let s = summarize(&BTreeMap::from([("a".into(), row)]))?;
        for method in [s.even, s.pips, s.frozen] {
            assert_eq!(method.known_static.every_swap.totals(), (6, 1, 1));
            assert_eq!(method.both_windows.some_swap.totals(), (0, 0, 0));
        }
        Ok(())
    }
}
