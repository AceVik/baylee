//! The last 24 hours of the measurements, a point a minute, for the longer
//! views of the administrator's client (`GET /manage/server`), and what the
//! store kept of the quarters of an hour before them ([`super::quarters`]). The
//! minutes are in memory like the hour beside them: a restart begins anew, and
//! the quarters fill what it left.

use std::collections::VecDeque;

use baylee_db::manage::machine::Kept;

use super::{Sample, float};

/// The minutes kept.
const MINUTES: usize = 24 * 60;
/// Fewer of a quarter's minutes than these say too little of it to be kept.
const ENOUGH: u32 = 5;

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
    people: Mean,
    answer_ms: Mean,
    net_in: Mean,
    net_out: Mean,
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
        self.people.join(other.people);
        self.answer_ms.join(other.answer_ms);
        self.net_in.join(other.net_in);
        self.net_out.join(other.net_out);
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
    /// Adds a sample: with it, how many people were here, how many games ran and
    /// how many requests failed since the one before.
    pub(super) fn add(&mut self, sample: &Sample, now: Now) {
        let Now {
            people,
            games,
            errors,
        } = now;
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
        span.people.add(people.map(f64::from));
        span.answer_ms.add(sample.answer_ms);
        span.net_in.add(sample.net_in);
        span.net_out.add(sample.net_out);
    }

    /// The minutes from `from` up to `until`, both in minutes, as one.
    fn span(&self, from: u64, until: u64) -> Span {
        let mut span = Span::default();
        let first = self.0.partition_point(|(minute, _)| *minute < from);
        for (_, minute) in self
            .0
            .range(first..)
            .take_while(|(minute, _)| *minute < until)
        {
            span.join(minute);
        }
        span
    }

    /// What was measured in the quarter of an hour that began at `at`, by the
    /// names the store keeps it under; nothing where too little was.
    pub(super) fn quarter(&self, at: u64) -> Vec<(&'static str, f64)> {
        let span = self.span(at / 60, at / 60 + 15);
        if span.minutes < ENOUGH {
            return Vec::new();
        }
        let mut one = DayHistory::default();
        one.push(at, &span);
        one.columns()
            .into_iter()
            .filter_map(|(what, column)| Some((what, (*column.first()?)?)))
            .collect()
    }

    /// The last `hours` as of `now`, in steps of `step_secs`, which are whole
    /// minutes. It begins with the first step anything was measured in.
    pub(super) fn history(&self, now: u64, hours: u16, step_secs: u32) -> DayHistory {
        let step = u64::from(step_secs / 60).max(1);
        let last = now / 60 / step;
        let wanted = last.saturating_sub(u64::from(hours) * 60 / step - 1);
        let mut history = DayHistory::default();
        let Some((begun, _)) = self.0.iter().find(|(minute, _)| minute / step >= wanted) else {
            return history;
        };
        for at in begun / step..=last {
            let span = self.span(at * step, (at + 1) * step);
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

/// What a sample is taken with.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Now {
    /// How many people are here.
    pub(super) people: Option<u32>,
    /// How many games run.
    pub(super) games: usize,
    /// How many requests failed since the sample before.
    pub(super) errors: u64,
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
    /// @description Accounts that were here.
    pub people: Vec<Option<f64>>,
    /// @description How long a game took to answer a seat that acted, in
    /// milliseconds; `null` where nobody acted.
    pub answer_ms: Vec<Option<f64>>,
    /// @description Bytes a second received.
    pub net_in: Vec<Option<f64>>,
    /// @description Bytes a second sent.
    pub net_out: Vec<Option<f64>>,
}

/// How many columns a [`DayHistory`] has beside the times.
const COLUMNS: usize = 13;

impl DayHistory {
    /// Each column with the name the store keeps it under: never changed, or
    /// what was kept before is lost.
    fn columns(&self) -> [(&'static str, &Vec<Option<f64>>); COLUMNS] {
        [
            ("cpu", &self.cpu),
            ("mem_used", &self.mem_used),
            ("disk_used", &self.disk_used),
            ("sockets", &self.sockets),
            ("games", &self.games),
            ("requests", &self.requests),
            ("errors", &self.errors),
            ("db_ms", &self.db_ms),
            ("db_ms_max", &self.db_ms_max),
            ("people", &self.people),
            ("answer_ms", &self.answer_ms),
            ("net_in", &self.net_in),
            ("net_out", &self.net_out),
        ]
    }

    fn columns_mut(&mut self) -> [(&'static str, &mut Vec<Option<f64>>); COLUMNS] {
        [
            ("cpu", &mut self.cpu),
            ("mem_used", &mut self.mem_used),
            ("disk_used", &mut self.disk_used),
            ("sockets", &mut self.sockets),
            ("games", &mut self.games),
            ("requests", &mut self.requests),
            ("errors", &mut self.errors),
            ("db_ms", &mut self.db_ms),
            ("db_ms_max", &mut self.db_ms_max),
            ("people", &mut self.people),
            ("answer_ms", &mut self.answer_ms),
            ("net_in", &mut self.net_in),
            ("net_out", &mut self.net_out),
        ]
    }

    /// The steps at `at` out of what the store kept, each `ago` seconds earlier:
    /// the same hours of another day. A step shorter than the store's is the one
    /// it lies in.
    pub(crate) fn of_kept(at: &[u64], kept: &Quarters, ago: u64) -> Self {
        let mut history = Self {
            at: at.to_vec(),
            ..Self::default()
        };
        for (what, column) in history.columns_mut() {
            let found: Vec<(u64, f64)> = kept
                .rows
                .iter()
                .filter(|one| one.what == what)
                .filter_map(|one| Some((u64::try_from(one.at).ok()?, one.value)))
                .collect();
            *column = at
                .iter()
                .map(|at| {
                    let at = at.checked_sub(ago)?;
                    let after = found.partition_point(|(begun, _)| *begun <= at);
                    let (begun, value) = found.get(after.checked_sub(1)?)?;
                    // Its own time, and not the last before a gap.
                    (at - begun < kept.step).then_some(*value)
                })
                .collect();
        }
        history
    }

    /// This history over the whole of the `secs` before `now`, in steps of
    /// `step`: what it lacks, from before the process began, out of what the
    /// store kept. It begins with the first step anything is known of.
    pub(crate) fn filled(&self, (now, secs, step): (u64, u64, u64), kept: &Quarters) -> Self {
        let last = now / step;
        let first = (last + 1).saturating_sub(secs / step);
        let at: Vec<u64> = (first..=last).map(|place| place * step).collect();
        let mut whole = Self::of_kept(&at, kept, 0);
        for ((_, own), (_, column)) in self.columns().into_iter().zip(whole.columns_mut()) {
            for (at, value) in self.at.iter().zip(own) {
                let place = (at / step).checked_sub(first).map(|place| place as usize);
                if let Some(of) = place.and_then(|place| column.get_mut(place))
                    && value.is_some()
                {
                    *of = *value;
                }
            }
        }
        let known = |place: &usize| {
            whole
                .columns()
                .iter()
                .any(|(_, column)| column[*place].is_some())
        };
        let begins = (0..at.len()).find(known).unwrap_or(at.len());
        whole.at.drain(..begins);
        for (_, column) in whole.columns_mut() {
            column.drain(..begins);
        }
        whole
    }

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
        self.people.push(span.people.value());
        self.answer_ms.push(span.answer_ms.value());
        self.net_in.push(span.net_in.value());
        self.net_out.push(span.net_out.value());
    }
}

/// What the store kept of a time, and in which steps.
#[derive(Debug, Default)]
pub(crate) struct Quarters {
    /// The figures, the oldest first.
    pub(crate) rows: Vec<Kept>,
    /// How many seconds each is the mean of.
    pub(crate) step: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(at: u64, db_ms: Option<f64>) -> Sample {
        Sample {
            resources: baylee_worker::resources::Process::default(),
            at,
            cpu: Some(0.5),
            load1: None,
            mem_used: Some(100),
            disk_used: None,
            net_in: Some(10.0),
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

    fn now(games: usize, errors: u64) -> Now {
        Now {
            people: Some(7),
            games,
            errors,
        }
    }

    fn kept(what: &str, at: u64, value: f64) -> Kept {
        Kept {
            what: what.into(),
            at: i64::try_from(at).unwrap(),
            value,
        }
    }

    #[test]
    fn a_quarter_is_named_as_it_was_and_too_little_of_one_is_none() {
        let mut day = Day::default();
        for minute in 0..5 {
            assert_eq!(day.quarter(START), [], "{minute} minutes are too few");
            day.add(&sample(START + minute * 60, Some(2.0)), now(3, 2));
        }
        let quarter = day.quarter(START);
        // What was never measured has no figure rather than a nought.
        assert_eq!(
            quarter,
            [
                ("cpu", 0.5),
                ("mem_used", 100.0),
                ("sockets", 4.0),
                ("games", 3.0),
                ("requests", 2.0),
                ("errors", 2.0),
                ("db_ms", 2.0),
                ("db_ms_max", 2.0),
                ("people", 7.0),
                ("net_in", 10.0),
            ]
        );
        assert_eq!(day.quarter(START + 900), []);
        assert_eq!(day.quarter(START - 900), []);
    }

    #[test]
    fn yesterday_is_the_same_hours_and_a_gap_in_it_stays_one() {
        const DAY: u64 = 86_400;
        let kept = Quarters {
            rows: vec![
                kept("cpu", START - DAY, 0.25),
                kept("games", START - DAY, 4.0),
                // The quarter after it is missing.
                kept("cpu", START - DAY + 1800, 0.75),
                kept("a figure of a later version", START - DAY, 1.0),
            ],
            step: 900,
        };
        let at: Vec<u64> = (0..8).map(|step| START + step * 300).collect();
        let before = DayHistory::of_kept(&at, &kept, DAY);
        assert_eq!(before.at, at, "it is drawn where today is");
        let (low, high) = (Some(0.25), Some(0.75));
        assert_eq!(before.cpu, [low, low, low, None, None, None, high, high]);
        assert_eq!(before.games[..4], [Some(4.0), Some(4.0), Some(4.0), None]);
        assert_eq!(before.people, [None; 8]);
        assert_eq!(DayHistory::of_kept(&at, &kept, u64::MAX).cpu, [None; 8]);
    }

    #[test]
    fn what_a_restart_left_is_filled_from_the_store() {
        let mut day = Day::default();
        day.add(&sample(START + 1800, Some(9.0)), now(1, 0));
        let own = day.history(START + 1800, 1, 900);
        assert_eq!(own.at, [START + 1800]);
        let kept = Quarters {
            rows: vec![
                kept("db_ms", START, 1.0),
                kept("db_ms", START + 1800, 5.0),
                kept("disk_used", START + 1800, 70.0),
            ],
            step: 900,
        };
        let whole = own.filled((START + 1800, 3600, 900), &kept);
        assert_eq!(whole.at, [0, 900, 1800].map(|secs| START + secs));
        assert_eq!(whole.db_ms, [Some(1.0), None, Some(9.0)], "its own wins");
        assert_eq!(whole.disk_used, [None, None, Some(70.0)]);
        assert_eq!(whole.cpu, [None, None, Some(0.5)]);
        let nothing = DayHistory::default().filled((START, 3600, 900), &Quarters::default());
        assert_eq!(nothing, DayHistory::default());
    }

    #[test]
    fn a_step_is_the_mean_of_its_minutes_and_a_gap_stays_one() {
        let mut day = Day::default();
        for minute in 0..5 {
            for second in [0, 30] {
                let ms = f64::from(u32::try_from(minute).unwrap());
                day.add(&sample(START + minute * 60 + second, Some(ms)), now(3, 1));
            }
        }
        // Ten minutes nobody measured, then one more.
        day.add(&sample(START + 15 * 60, None), now(1, 0));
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
            day.add(&sample(START + minute * 60, Some(1.0)), Now::default());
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
        day.add(&sample(START, Some(1.0)), now(0, 1));
        day.add(&sample(START - 600, Some(3.0)), now(0, 1));
        assert_eq!(day.0.len(), 1);
        assert_eq!(day.history(START, 1, 60).db_ms, [Some(2.0)]);
    }
}
