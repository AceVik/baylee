//! One presence per directed disagreement, zone and exchange. Compute
//! disagreements on individual cards before collecting their union.
use super::super::{
    Effect,
    conflicts::conflicts,
    windows::opposition::{Opposition, Pair},
};
use super::{BTreeSet, Batch, Contrast, Draws, Exchange, Result, ensure};
use baylee_core::decklimits;

mod list;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Axis {
    EarlierLater,
    ReserveEarlier,
    ReserveLater,
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Signals {
    gain_then_loss: BTreeSet<Axis>,
    loss_then_gain: BTreeSet<Axis>,
}

impl Signals {
    fn read<'a>(cards: impl Iterator<Item = &'a Effect<Opposition>>) -> Self {
        let mut result = Self::default();
        for card in cards {
            let Effect::Measured { draws, .. } = card else {
                continue;
            };
            for (axis, pair) in [
                (Axis::EarlierLater, draws.earlier_later),
                (Axis::ReserveEarlier, draws.reserve_earlier),
                (Axis::ReserveLater, draws.reserve_later),
            ] {
                match pair {
                    Pair::GainThenLoss => result.gain_then_loss.insert(axis),
                    Pair::LossThenGain => result.loss_then_gain.insert(axis),
                    Pair::NoConflict => continue,
                };
            }
        }
        result
    }

    fn any(&self) -> bool {
        !self.gain_then_loss.is_empty() || !self.loss_then_gain.is_empty()
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Swap {
    leaders: usize,
    known_static: usize,
    both_windows: usize,
    main: Signals,
    command: Signals,
}

fn signals(row: Contrast<Draws>) -> Result<Swap> {
    let pairs = row.oppositions();
    let leaders = pairs.command.len();
    ensure!((1..=decklimits::MAX_COMMANDERS).contains(&leaders));
    let mut known_static = 0;
    let mut both_windows = 0;
    for effect in pairs.command.values() {
        match effect {
            Effect::Measured { .. } => {
                known_static += 1;
                both_windows += 1;
            }
            Effect::StaticOnly(Some(_)) => known_static += 1,
            Effect::StaticOnly(None)
            | Effect::Outside
            | Effect::Unconfirmed
            | Effect::ZeroValue => {}
        }
    }
    let main = Signals::read(pairs.main.values());
    let command = Signals::read(pairs.command.values());
    let old = conflicts(&row.folded());
    ensure!(main.any() == old.main.within_card());
    ensure!(command.any() == old.command.within_card());
    Ok(Swap {
        leaders,
        known_static,
        both_windows,
        main,
        command,
    })
}

#[derive(Debug, PartialEq, Eq)]
enum Exchanges {
    Abstained,
    Forced([u32; 5]),
    Choice {
        original: [u32; 5],
        rows: Vec<(Exchange, Swap)>,
    },
}

impl Batch<Draws> {
    fn window_signals(self) -> Result<Exchanges> {
        Ok(match self {
            Self::Abstained => Exchanges::Abstained,
            Self::Forced(fill) => Exchanges::Forced(fill),
            Self::Choice { original, rows } => {
                let (_, first) = rows
                    .first()
                    .ok_or_else(|| anyhow::anyhow!("empty exchange set"))?;
                let main: Vec<_> = first.main.keys().copied().collect();
                let command: Vec<_> = first.command.keys().copied().collect();
                let mut seen = BTreeSet::new();
                let mut out = Vec::with_capacity(rows.len());
                for (swap, row) in rows {
                    ensure!(row.main.keys().eq(&main) && row.command.keys().eq(&command));
                    ensure!(seen.insert((swap.removed, swap.added)));
                    out.push((swap, signals(row)?));
                }
                Exchanges::Choice {
                    original,
                    rows: out,
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Counts, Rule, batch_windows};
    use super::*;
    use Axis::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, KEDISS_EMBERCLAW_FAMILIAR as KEDISS,
        LIGHTNING_BOLT as BOLT, WASTES,
    };
    use std::cmp::Ordering::{self, Equal, Greater, Less};
    use std::collections::BTreeMap;

    fn measured(reserve: Ordering, earlier: Ordering, later: Ordering) -> Effect<Draws> {
        Effect::Measured {
            reserve,
            draws: Draws { earlier, later },
        }
    }

    #[test]
    fn repeated_cards_do_not_multiply_signals_and_both_directions_survive() -> Result<()> {
        let row = signals(Contrast {
            main: BTreeMap::from([
                (BOLT, measured(Greater, Less, Less)),
                (COUNTERSPELL, measured(Greater, Less, Less)),
            ]),
            command: BTreeMap::from([
                (ESIOR, measured(Greater, Greater, Less)),
                (KEDISS, measured(Less, Less, Greater)),
            ]),
        })?;
        assert_eq!((row.leaders, row.known_static, row.both_windows), (2, 2, 2));
        assert_eq!(
            row.main.gain_then_loss,
            BTreeSet::from([ReserveEarlier, ReserveLater])
        );
        assert!(row.main.loss_then_gain.is_empty());
        assert_eq!(
            row.command.gain_then_loss,
            BTreeSet::from([EarlierLater, ReserveLater])
        );
        assert_eq!(row.command.loss_then_gain, row.command.gain_then_loss);
        Ok(())
    }

    #[test]
    fn missing_windows_never_enter_the_fully_measured_count() -> Result<()> {
        for gap in [
            Effect::Unconfirmed,
            Effect::ZeroValue,
            Effect::Outside,
            Effect::StaticOnly(None),
        ] {
            let row = signals(Contrast {
                main: BTreeMap::new(),
                command: BTreeMap::from([(ESIOR, gap), (KEDISS, Effect::StaticOnly(Some(Equal)))]),
            })?;
            assert_eq!((row.leaders, row.known_static, row.both_windows), (2, 1, 0));
            assert!(!row.command.any());
        }
        let mixed = signals(Contrast {
            main: BTreeMap::new(),
            command: BTreeMap::from([
                (ESIOR, measured(Less, Greater, Less)),
                (KEDISS, Effect::StaticOnly(Some(Greater))),
            ]),
        })?;
        assert_eq!(
            (mixed.leaders, mixed.known_static, mixed.both_windows),
            (2, 2, 1)
        );
        assert_eq!(
            mixed.command.loss_then_gain,
            BTreeSet::from([ReserveEarlier])
        );
        assert_eq!(mixed.command.gain_then_loss, BTreeSet::from([EarlierLater]));
        Ok(())
    }

    #[test]
    fn opposing_partners_do_not_imply_a_within_card_conflict() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let make = || batch_windows(&rest, 6, &[ESIOR, KEDISS], Rule::Even);
        let Exchanges::Choice { rows, .. } = make()?.window_signals()? else {
            anyhow::bail!("missing exchanges")
        };
        assert_eq!(rows.len(), 2);
        for (_, row) in rows {
            assert_eq!((row.leaders, row.known_static, row.both_windows), (2, 2, 2));
            assert!(!row.main.any() && !row.command.any());
        }
        let mut bad = make()?;
        if let Batch::Choice { rows, .. } = &mut bad {
            rows[1].0 = rows[0].0;
        }
        assert!(bad.window_signals().is_err());
        assert_eq!(
            Batch::<Draws>::Abstained.window_signals()?,
            Exchanges::Abstained
        );
        let forced = [0, 0, 0, 98, 0];
        assert_eq!(
            Batch::<Draws>::Forced(forced).window_signals()?,
            Exchanges::Forced(forced)
        );
        Ok(())
    }
}
