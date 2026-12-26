//! The last 24 hours of the measurements, a point a minute, for the longer
//! views of the administrator's client (`GET /manage/server`). In memory like
//! the hour beside it: a restart begins anew.

use std::collections::VecDeque;

use super::{Sample, float};

/// The minutes kept.
const MINUTES: usize = 24 * 60;

/// A mean in the making.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mean {
    sum: f64,
    of: u32,
}

impl Mean {
    fn add(&mut self, value: Option<f64>) {
        if let Some(value) = value {
            self.sum += value;
            self.of += 1;
        }
    }

    fn join(&mut self, other: Self) {
        self.sum += other.sum;
        self.of += other.of;
    }

    fn value(self) -> Option<f64> {
        (self.of > 0).then(|| self.sum / f64::from(self.of))
    }
}

/// One minute, or the minutes of one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Span {
    minutes: u32,
    cpu: Mean,
    mem_used: Mean,
    disk_used: Mean,
    sockets: Mean,
    games: Mean,
    requests: Mean,
    errors: u64,
    db_ms: Mean,
    db_ms_max: Option<f64>,
}

impl Span {
    fn join(&mut self, other: &Self) {
        self.minutes += other.minutes;
        self.cpu.join(other.cpu);
        self.mem_used.join(other.mem_used);
        self.disk_used.join(other.disk_used);
        self.sockets.join(other.sockets);
        self.games.join(other.games);
        self.requests.join(other.requests);
        self.errors += other.errors;
        self.db_ms.join(other.db_ms);
        self.db_ms_max = longer(self.db_ms_max, other.db_ms_max);
    }
}

fn longer(one: Option<f64>, other: Option<f64>) -> Option<f64> {
    match (one, other) {
        (Some(one), Some(other)) => Some(one.max(other)),
        (one, other) => one.or(other),
    }
}

/// The day's minutes, the oldest first.
#[derive(Debug, Default)]
pub(super) struct Day(VecDeque<(u64, Span)>);

impl Day {
    /// Adds a sample: with it, how many games ran and how many requests failed
    /// since the one before.
    pub(super) fn add(&mut self, sample: &Sample, games: usize, errors: u64) {
        let minute = sample.at / 60;
        // The clock may be set back; what is measured then belongs to the
        // newest minute there is.
        let begins = self.0.back().is_none_or(|(last, _)| *last < minute);
        if begins {
            if self.0.len() == MINUTES {
                self.0.pop_front();
            }
            let span = Span {
                minutes: 1,
                ..Span::default()
            };
            self.0.push_back((minute, span));
        }
        let Some((_, span)) = self.0.back_mut() else {
            return;
        };
        span.cpu.add(sample.cpu.map(f64::from));
        span.mem_used.add(sample.mem_used.map(float));
        span.disk_used.add(sample.disk_used.map(float));
        span.sockets.add(sample.sockets.map(f64::from));
        span.games.add(u32::try_from(games).ok().map(f64::from));
        span.requests.add(Some(sample.requests));
        span.errors += errors;
        span.db_ms.add(sample.db_ms);
        span.db_ms_max = longer(span.db_ms_max, sample.db_ms);
    }

    /// The last `hours` as of `now`, in steps of `step_secs`, which are whole
    /// minutes. It begins with the first step anything was measured in.
    pub(super) fn history(&self, now: u64, hours: u8, step_secs: u32) -> DayHistory {
        let step = u64::from(step_secs / 60).max(1);
        let last = now / 60 / step;
        let wanted = last.saturating_sub(u64::from(hours) * 60 / step - 1);
        let mut history = DayHistory::default();
        let Some((begun, _)) = self.0.iter().find(|(minute, _)| minute / step >= wanted) else {
            return history;
        };
        for at in begun / step..=last {
            let mut span = Span::default();
            let from = self.0.partition_point(|(minute, _)| *minute < at * step);
            for (_, minute) in self
                .0
                .range(from..)
                .take_while(|(minute, _)| *minute < (at + 1) * step)
            {
                span.join(minute);
            }
            history.push(at * step * 60, &span);
        }
        history
    }

    /// How many requests failed in the last five minutes, hour and day.
    pub(super) fn errors(&self, now: u64) -> ErrorCounts {
        let last = |minutes: u64| {
            let from = (now / 60).saturating_sub(minutes - 1);
            self.0
                .iter()
                .rev()
                .take_while(|(minute, _)| *minute >= from)
                .map(|(_, span)| span.errors)
                .sum()
        };
        ErrorCounts {
            last_5m: last(5),
            last_hour: last(60),
            last_24h: last(24 * 60),
        }
    }
}

/// Requests answered with an error of the gateway's own (`5xx`).
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[allow(clippy::struct_field_names)] // the answer's own words
pub struct ErrorCounts {
    /// @description In the last five minutes.
    pub last_5m: u64,
    /// @description In the last hour.
    pub last_hour: u64,
    /// @description In the last 24 hours, or since the gateway started.
    pub last_24h: u64,
}

/// A day's measurements, a list for each: every list has one value a step,
/// `null` where nothing was measured. A value is the mean of its step unless its
/// name says otherwise.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct DayHistory {
    /// @description When each step began, in Unix seconds.
    pub at: Vec<u64>,
    /// @description The share of all cores that was busy, 0 to 1.
    pub cpu: Vec<Option<f64>>,
    /// @description Memory in use, in bytes.
    pub mem_used: Vec<Option<f64>>,
    /// @description Disk in use, in bytes.
    pub disk_used: Vec<Option<f64>>,
    /// @description Open sockets.
    pub sockets: Vec<Option<f64>>,
    /// @description Running games.
    pub games: Vec<Option<f64>>,
    /// @description Requests a second.
    pub requests: Vec<Option<f64>>,
    /// @description Requests a minute that failed (`5xx`).
    pub errors: Vec<Option<f64>>,
    /// @description The database's answer time, in milliseconds.
    pub db_ms: Vec<Option<f64>>,
    /// @description The longest of them in the step.
    pub db_ms_max: Vec<Option<f64>>,
}

impl DayHistory {
    fn push(&mut self, at: u64, span: &Span) {
        self.at.push(at);
        self.cpu.push(span.cpu.value());
        self.mem_used.push(span.mem_used.value());
        self.disk_used.push(span.disk_used.value());
        self.sockets.push(span.sockets.value());
        self.games.push(span.games.value());
        self.requests.push(span.requests.value());
        self.errors
            .push((span.minutes > 0).then(|| float(span.errors) / f64::from(span.minutes)));
        self.db_ms.push(span.db_ms.value());
        self.db_ms_max.push(span.db_ms_max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(at: u64, db_ms: Option<f64>) -> Sample {
        Sample {
            at,
            cpu: Some(0.5),
            load1: None,
            mem_used: Some(100),
            disk_used: None,
            net_in: None,
            net_out: None,
            sockets: Some(4),
            requests: 2.0,
            gateway_cpu: None,
            gateway_rss: None,
            db_ms,
            db_busy: None,
            frames: 0.0,
            frame_bytes: 0.0,
            answer_ms: None,
            games: Vec::new(),
        }
    }

    /// 08:00 on a round hour.
    const START: u64 = 1_800_000_000;

    #[test]
    fn a_step_is_the_mean_of_its_minutes_and_a_gap_stays_one() {
        let mut day = Day::default();
        for minute in 0..5 {
            for second in [0, 30] {
                let ms = f64::from(u32::try_from(minute).unwrap());
                day.add(&sample(START + minute * 60 + second, Some(ms)), 3, 1);
            }
        }
        // Ten minutes nobody measured, then one more.
        day.add(&sample(START + 15 * 60, None), 1, 0);
        let history = day.history(START + 15 * 60, 1, 300);
        assert_eq!(history.at, [0, 300, 600, 900].map(|secs| START + secs));
        assert_eq!(history.db_ms, [Some(2.0), None, None, None]);
        assert_eq!(history.db_ms_max, [Some(4.0), None, None, None]);
        assert_eq!(history.games, [Some(3.0), None, None, Some(1.0)]);
        assert_eq!(history.errors, [Some(2.0), None, None, Some(0.0)]);
        assert_eq!(history.disk_used, [None; 4]);
        assert_eq!(day.errors(START + 4 * 60).last_5m, 10);
        assert_eq!(day.errors(START + 6 * 60).last_5m, 6);
        assert_eq!(day.errors(START + 15 * 60).last_hour, 10);
    }

    #[test]
    fn an_hour_is_no_longer_than_an_hour_and_a_day_no_longer_than_a_day() {
        let mut day = Day::default();
        let minutes = 24 * 60 + 90;
        for minute in 0..minutes {
            day.add(&sample(START + minute * 60, Some(1.0)), 0, 0);
        }
        let now = START + (minutes - 1) * 60 + 59;
        assert_eq!(day.0.len(), MINUTES);
        for (hours, step, points) in [(1, 60, 60), (6, 300, 72), (24, 900, 96)] {
            let history = day.history(now, hours, step);
            assert_eq!(history.at.len(), points, "{hours} hours");
            assert!(history.cpu.iter().all(Option::is_some), "{hours} hours");
        }
        assert!(day.history(now + 86_400 * 2, 24, 900).at.is_empty());
    }

    #[test]
    fn a_clock_set_back_adds_to_the_newest_minute() {
        let mut day = Day::default();
        day.add(&sample(START, Some(1.0)), 0, 1);
        day.add(&sample(START - 600, Some(3.0)), 0, 1);
        assert_eq!(day.0.len(), 1);
        assert_eq!(day.history(START, 1, 60).db_ms, [Some(2.0)]);
    }
}
