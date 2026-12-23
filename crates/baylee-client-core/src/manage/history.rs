//! An hour of a gateway's measurements, kept from answers that bring only
//! what is new.

use std::collections::VecDeque;

use super::answers::{Metrics, Samples};

/// Which measurement a chart draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Column {
    /// The machine's processor, a share.
    Cpu,
    /// The machine's memory, bytes.
    Memory,
    /// The gateway's processor, cores.
    GatewayCpu,
    /// The gateway's memory, bytes.
    GatewayMemory,
    /// The database's answer time, milliseconds.
    Database,
    /// The games' answer time, milliseconds.
    Answer,
}

impl Column {
    /// All of them, in the order they are kept.
    pub const ALL: [Self; 6] = [
        Self::Cpu,
        Self::Memory,
        Self::GatewayCpu,
        Self::GatewayMemory,
        Self::Database,
        Self::Answer,
    ];

    const fn at(self) -> usize {
        self as usize
    }

    fn of(self, samples: &Samples) -> &[Option<f64>] {
        match self {
            Self::Cpu => &samples.cpu,
            Self::Memory => &samples.mem_used,
            Self::GatewayCpu => &samples.gateway_cpu,
            Self::GatewayMemory => &samples.gateway_rss,
            Self::Database => &samples.db_ms,
            Self::Answer => &samples.answer_ms,
        }
    }
}

/// How many samples are kept whatever a gateway says: it says 720.
const MOST: usize = 2_000;

/// The kept samples.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    at: VecDeque<u64>,
    columns: [VecDeque<Option<f64>>; 6],
}

impl History {
    /// The moment of the newest sample, which the next question names.
    #[must_use]
    pub fn since(&self) -> Option<u64> {
        self.at.back().copied()
    }

    /// Takes the samples of `metrics` that are newer than what is here.
    pub fn take(&mut self, metrics: &Metrics) {
        let samples = &metrics.history;
        let newest = self.since();
        for (row, at) in samples.at.iter().enumerate() {
            if newest.is_some_and(|newest| *at <= newest) {
                continue;
            }
            self.at.push_back(*at);
            for column in Column::ALL {
                let value = column.of(samples).get(row).copied().flatten();
                self.columns[column.at()].push_back(value.filter(|v| v.is_finite()));
            }
        }
        let keep = metrics.keep.clamp(1, MOST);
        while self.at.len() > keep {
            self.at.pop_front();
            for column in &mut self.columns {
                column.pop_front();
            }
        }
    }

    /// `column` in at most `bars` bars, oldest first, each the mean of its
    /// samples as a share of `top`; `None` where nothing was measured. The
    /// newest sample is in the last bar, and an hour that is not full yet
    /// leaves the first ones empty.
    #[must_use]
    pub fn bars(&self, column: Column, bars: usize, keep: usize, top: f64) -> Vec<Option<f32>> {
        let values = &self.columns[column.at()];
        let bars = bars.max(1);
        let each = keep.clamp(1, MOST).div_ceil(bars).max(1);
        let mut out = vec![None; bars];
        // Counted from the newest end by the sample's own number, so a bar
        // keeps its samples while new ones come and only moves as a whole.
        let first = self.at.back().map_or(0, |at| (at / 5) as usize % each) + 1;
        let mut left = values.iter().rev();
        for (n, bar) in out.iter_mut().rev().enumerate() {
            let take = if n == 0 { first } else { each };
            let mut sum = 0.0;
            let mut count = 0_u32;
            for value in left.by_ref().take(take).flatten() {
                sum += value;
                count += 1;
            }
            if count > 0 && top > 0.0 {
                #[allow(clippy::cast_possible_truncation)] // a share, clamped
                {
                    *bar = Some((sum / f64::from(count) / top).clamp(0.0, 1.0) as f32);
                }
            }
        }
        out
    }

    /// The largest value of `column`, or 0.
    #[must_use]
    pub fn most(&self, column: Column) -> f64 {
        self.columns[column.at()]
            .iter()
            .flatten()
            .fold(0.0, |most, value| most.max(*value))
    }
}
