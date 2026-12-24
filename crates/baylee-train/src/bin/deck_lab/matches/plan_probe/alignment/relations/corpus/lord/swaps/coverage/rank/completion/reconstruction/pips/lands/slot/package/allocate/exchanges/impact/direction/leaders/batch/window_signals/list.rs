//! One list and one rule. Ranges count simultaneously observed leaders
//! in a single exchange. They say nothing about which partner was seen.
use super::super::super::super::super::super::BASICS;
use super::{BTreeSet, Exchange, Exchanges, Result, Signals, decklimits, ensure};

mod paired;

#[derive(Debug, PartialEq, Eq)]
struct Bounds {
    min: usize,
    max: usize,
}

impl Bounds {
    fn new(n: usize) -> Self {
        Self { min: n, max: n }
    }

    fn include(&mut self, n: usize) {
        self.min = self.min.min(n);
        self.max = self.max.max(n);
    }
}

#[derive(Debug, PartialEq, Eq)]
enum List {
    Abstained,
    Forced([u32; 5]),
    Choice {
        leaders: usize,
        known_static: Bounds,
        both_windows: Bounds,
        main: Signals,
        command: Signals,
    },
}

impl Signals {
    fn include(&mut self, other: Self) {
        self.gain_then_loss.extend(other.gain_then_loss);
        self.loss_then_gain.extend(other.loss_then_gain);
    }
}

fn check_swap(mut fill: [u32; 5], swap: Exchange) -> Result<()> {
    let index = |land| {
        BASICS
            .iter()
            .position(|&id| id == land)
            .ok_or_else(|| anyhow::anyhow!("not an ordinary basic"))
    };
    let from = index(swap.removed)?;
    let to = index(swap.added)?;
    ensure!(from != to && fill[from] > 0);
    fill[from] -= 1;
    fill[to] = decklimits::copies(fill[to], 1)?;
    ensure!(fill == swap.fill);
    Ok(())
}

fn summarize(input: Exchanges) -> Result<List> {
    let (original, rows) = match input {
        Exchanges::Abstained => return Ok(List::Abstained),
        Exchanges::Forced(fill) => {
            ensure!(fill.iter().filter(|&&n| n > 0).count() == 1);
            fill.into_iter().try_fold(0, decklimits::copies)?;
            return Ok(List::Forced(fill));
        }
        Exchanges::Choice { original, rows } => (original, rows),
    };
    original.into_iter().try_fold(0, decklimits::copies)?;
    let (_, first) = rows
        .first()
        .ok_or_else(|| anyhow::anyhow!("empty exchange set"))?;
    let leaders = first.leaders;
    ensure!((1..=decklimits::MAX_COMMANDERS).contains(&leaders));
    let mut known_static = Bounds::new(first.known_static);
    let mut both_windows = Bounds::new(first.both_windows);
    let mut main = Signals::default();
    let mut command = Signals::default();
    let mut seen = BTreeSet::new();
    for (swap, row) in rows {
        check_swap(original, swap)?;
        ensure!(seen.insert((swap.removed, swap.added)));
        ensure!(row.leaders == leaders);
        ensure!(row.both_windows <= row.known_static && row.known_static <= leaders);
        ensure!(row.both_windows > 0 || !row.command.any());
        if row.both_windows == 1 {
            ensure!(
                row.command
                    .gain_then_loss
                    .is_disjoint(&row.command.loss_then_gain)
            );
            ensure!(row.command.gain_then_loss.len() + row.command.loss_then_gain.len() <= 2);
        }
        known_static.include(row.known_static);
        both_windows.include(row.both_windows);
        main.include(row.main);
        command.include(row.command);
    }
    Ok(List::Choice {
        leaders,
        known_static,
        both_windows,
        main,
        command,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{Axis::*, Swap};
    use super::*;
    use baylee_core::generated::index::{ISLAND, MOUNTAIN};

    const A: Exchange = Exchange {
        removed: ISLAND,
        added: MOUNTAIN,
        fill: [0, 2, 0, 4, 0],
    };
    const B: Exchange = Exchange {
        removed: MOUNTAIN,
        added: ISLAND,
        fill: [0, 4, 0, 2, 0],
    };

    fn row(leaders: usize, known_static: usize, both_windows: usize) -> Swap {
        Swap {
            leaders,
            known_static,
            both_windows,
            command: Signals::default(),
            main: Signals::default(),
        }
    }

    fn input(rows: Vec<(Exchange, Swap)>) -> Exchanges {
        Exchanges::Choice {
            original: [0, 3, 0, 3, 0],
            rows,
        }
    }

    #[test]
    fn opposite_signals_survive_without_inventing_a_second_observed_partner() -> Result<()> {
        let make = || {
            let mut first = row(2, 1, 1);
            first.command.gain_then_loss.insert(EarlierLater);
            first.main.loss_then_gain.insert(ReserveEarlier);
            let mut second = row(2, 1, 1);
            second.command.loss_then_gain.insert(EarlierLater);
            second
                .main
                .loss_then_gain
                .extend([ReserveEarlier, ReserveLater]);
            vec![(A, first), (B, second)]
        };
        let result = summarize(input(make()))?;
        let mut reversed = make();
        reversed.reverse();
        assert_eq!(summarize(input(reversed))?, result);
        assert_eq!(
            result,
            List::Choice {
                leaders: 2,
                known_static: Bounds::new(1),
                both_windows: Bounds::new(1),
                main: Signals {
                    loss_then_gain: BTreeSet::from([ReserveEarlier, ReserveLater]),
                    ..Signals::default()
                },
                command: Signals {
                    gain_then_loss: BTreeSet::from([EarlierLater]),
                    loss_then_gain: BTreeSet::from([EarlierLater]),
                }
            }
        );
        Ok(())
    }

    #[test]
    fn denominators_remain_separate_from_signal_presence() -> Result<()> {
        let forced = [0, 0, 0, 20, 0];
        assert_eq!(summarize(Exchanges::Abstained)?, List::Abstained);
        assert_eq!(summarize(Exchanges::Forced(forced))?, List::Forced(forced));
        for (rows, leaders, known_static, both_windows) in [
            (vec![(A, row(1, 1, 0))], 1, Bounds::new(1), Bounds::new(0)),
            (
                vec![(A, row(2, 1, 1)), (B, row(2, 2, 2))],
                2,
                Bounds { min: 1, max: 2 },
                Bounds { min: 1, max: 2 },
            ),
            (
                vec![(A, row(2, 0, 0)), (B, row(2, 2, 1))],
                2,
                Bounds { min: 0, max: 2 },
                Bounds { min: 0, max: 1 },
            ),
        ] {
            assert_eq!(
                summarize(input(rows))?,
                List::Choice {
                    leaders,
                    known_static,
                    both_windows,
                    main: Signals::default(),
                    command: Signals::default(),
                }
            );
        }
        Ok(())
    }

    #[test]
    fn opposite_changes_in_separate_swaps_do_not_form_a_pair() -> Result<()> {
        use super::super::{Batch, Contrast, Draws, Effect};
        use baylee_core::generated::index::{
            ESIOR_WARDWING_FAMILIAR as ESIOR, KEDISS_EMBERCLAW_FAMILIAR as KEDISS,
        };
        use std::{
            cmp::Ordering::{Greater, Less},
            collections::BTreeMap,
        };
        let change = |id, order| Contrast {
            main: BTreeMap::new(),
            command: BTreeMap::from([(
                id,
                Effect::Measured {
                    reserve: order,
                    draws: Draws {
                        earlier: order,
                        later: order,
                    },
                },
            )]),
        };
        let make = |id| Batch::Choice {
            original: [0, 3, 0, 3, 0],
            rows: vec![(A, change(ESIOR, Less)), (B, change(id, Greater))],
        };
        let List::Choice { command, .. } = summarize(make(ESIOR).window_signals()?)? else {
            anyhow::bail!("expected a choice")
        };
        assert!(!command.any());
        assert!(make(KEDISS).window_signals().is_err());
        Ok(())
    }

    #[test]
    fn malformed_rows_are_rejected_before_union() {
        let mut missing = row(1, 1, 0);
        missing.command.gain_then_loss.insert(ReserveEarlier);
        let mut impossible = row(2, 2, 1);
        impossible.command.gain_then_loss.insert(EarlierLater);
        impossible.command.loss_then_gain.insert(EarlierLater);
        for rows in [
            vec![],
            vec![(A, row(0, 0, 0))],
            vec![(A, row(3, 1, 1))],
            vec![(A, row(1, 2, 1))],
            vec![(A, row(2, 0, 1))],
            vec![(A, row(1, 1, 1)), (B, row(2, 1, 1))],
            vec![(A, row(1, 1, 1)), (A, row(1, 1, 1))],
            vec![(Exchange { fill: B.fill, ..A }, row(1, 1, 1))],
            vec![(A, missing)],
            vec![(A, impossible)],
        ] {
            assert!(summarize(input(rows)).is_err());
        }
        assert!(summarize(Exchanges::Forced([0; 5])).is_err());
    }
}
