//! Days and moments of the administration's pages in the reader's own clock.
//! The servers answer in UTC: moments in RFC 3339 or Unix seconds, days as
//! `2026-12-24` or counted from 1970.

use time::{Date, OffsetDateTime};

use crate::i18n::{Lang, Phrase};
use crate::replay::library::rfc3339_ms;

const DAY: i64 = 86_400;

/// The reader's clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    /// Unix seconds.
    pub now: i64,
    /// How far the reader is east of UTC, in seconds.
    pub offset: i32,
}

/// A server's moment as Unix seconds.
#[must_use]
pub fn seconds(text: &str) -> Option<i64> {
    i64::try_from(rfc3339_ms(text)? / 1000).ok()
}

/// A server's day, counted from 1970.
#[must_use]
pub fn day_number(text: &str) -> Option<i64> {
    seconds(&format!("{}T00:00:00Z", text.get(..10)?)).map(|at| at / DAY)
}

/// A moment as the servers write it.
#[must_use]
pub fn written(at: i64) -> Option<String> {
    let at = OffsetDateTime::from_unix_timestamp(at).ok()?;
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    ))
}

/// A day as the servers write it.
#[must_use]
pub fn written_day(day: i64) -> Option<String> {
    written(day * DAY).and_then(|at| at.get(..10).map(str::to_owned))
}

fn date(day: i64) -> Option<Date> {
    OffsetDateTime::from_unix_timestamp(day.checked_mul(DAY)?)
        .ok()
        .map(OffsetDateTime::date)
}

impl Clock {
    /// `at` as the reader's clock shows it.
    fn local(self, at: i64) -> Option<OffsetDateTime> {
        OffsetDateTime::from_unix_timestamp(at + i64::from(self.offset)).ok()
    }

    /// This clock at the last full hour, so that what is counted from it
    /// stays the same for an hour.
    #[must_use]
    pub const fn at_the_hour(self) -> Self {
        Self {
            now: self.now - self.now.rem_euclid(3_600),
            offset: self.offset,
        }
    }

    /// The reader's day, counted from 1970.
    #[must_use]
    pub fn today(self) -> i64 {
        (self.now + i64::from(self.offset)).div_euclid(DAY)
    }

    /// The day in UTC, by which the servers count.
    #[must_use]
    pub fn today_utc(self) -> i64 {
        self.now.div_euclid(DAY)
    }

    /// A day with its month, and its year where that is another.
    #[must_use]
    pub fn day(self, lang: Lang, day: i64) -> String {
        let Some(date) = date(day) else {
            return String::new();
        };
        let words = lang.month_day(date);
        let this_year = self.local(self.now).map(OffsetDateTime::year);
        if this_year == Some(date.year()) {
            words
        } else {
            format!("{words} {}", date.year())
        }
    }

    /// The seconds since midnight.
    #[must_use]
    pub fn of_day(self, at: i64) -> i64 {
        (at + i64::from(self.offset)).rem_euclid(DAY)
    }

    /// The hour and the minute.
    #[must_use]
    pub fn hour(self, at: i64) -> String {
        self.local(at).map_or_else(String::new, |at| {
            format!("{:02}:{:02}", at.hour(), at.minute())
        })
    }

    /// The hour alone today, the day before it otherwise.
    #[must_use]
    pub fn moment(self, lang: Lang, at: i64) -> String {
        let day = (at + i64::from(self.offset)).div_euclid(DAY);
        if day == self.today() {
            self.hour(at)
        } else {
            format!("{}, {}", self.day(lang, day), self.hour(at))
        }
    }

    /// A server's RFC 3339 moment, as [`Clock::moment`]; the text itself where
    /// it is none.
    #[must_use]
    pub fn said(self, lang: Lang, text: &str) -> String {
        seconds(text).map_or_else(|| text.to_owned(), |at| self.moment(lang, at))
    }

    /// How long ago a day of the server's was.
    #[must_use]
    pub fn day_ago(self, lang: Lang, day: i64) -> String {
        match self.today_utc() - day {
            ..=0 => Phrase::ManageToday.text(lang).to_owned(),
            1 => Phrase::ManageYesterday.text(lang).to_owned(),
            days => {
                let days = usize::try_from(days).unwrap_or(usize::MAX);
                Phrase::ManageDaysAgo.fill_count(lang, days, &[&days.to_string()])
            }
        }
    }

    /// How many seconds ago `at` was.
    #[must_use]
    pub fn since(self, at: i64) -> u64 {
        u64::try_from(self.now - at).unwrap_or(0)
    }
}

/// A weekday's short name, Monday first.
#[must_use]
pub fn weekday(lang: Lang, day: usize) -> &'static str {
    const DAYS: [Phrase; 7] = [
        Phrase::ManageMonday,
        Phrase::ManageTuesday,
        Phrase::ManageWednesday,
        Phrase::ManageThursday,
        Phrase::ManageFriday,
        Phrase::ManageSaturday,
        Phrase::ManageSunday,
    ];
    DAYS[day % 7].text(lang)
}

/// A week of hours in UTC, Monday first, moved to the reader's clock: seven
/// rows of twenty-four. An offset that is no whole number of hours counts to
/// the hour it is nearest to.
#[must_use]
pub fn week_here(hours: &[Vec<u64>], offset: i32) -> Vec<Vec<u64>> {
    let by = (f64::from(offset) / 3600.0).round() as i64;
    let mut here = vec![vec![0; 24]; 7];
    for (day, row) in hours.iter().enumerate().take(7) {
        for (hour, count) in row.iter().enumerate().take(24) {
            let at = (day as i64 * 24 + hour as i64 + by).rem_euclid(7 * 24);
            here[(at / 24) as usize][(at % 24) as usize] += count;
        }
    }
    here
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLOCK: Clock = Clock {
        // 2026-12-24T18:30:00Z
        now: 1_798_137_000,
        offset: 3600,
    };

    #[test]
    fn a_moment_is_said_in_the_readers_clock() {
        assert_eq!(seconds("2026-12-24T18:30:00Z"), Some(CLOCK.now));
        assert_eq!(written(CLOCK.now).as_deref(), Some("2026-12-24T18:30:00Z"));
        assert_eq!(CLOCK.said(Lang::En, "2026-12-24T18:28:41Z"), "19:28");
        assert_eq!(
            CLOCK.said(Lang::De, "2026-12-23T23:10:00Z"),
            "00:10",
            "it was after midnight here"
        );
        assert_eq!(
            CLOCK.said(Lang::En, "2026-12-23T22:10:00Z"),
            "23 Dec, 23:10"
        );
        assert_eq!(CLOCK.said(Lang::En, "soon"), "soon");
    }

    #[test]
    fn a_day_of_another_year_says_which() {
        let day = day_number("2026-12-24").expect("a day");
        assert_eq!(written_day(day).as_deref(), Some("2026-12-24"));
        assert_eq!(CLOCK.day(Lang::En, day), "24 Dec");
        assert_eq!(CLOCK.day(Lang::En, day - 365), "24 Dec 2025");
        assert_eq!(CLOCK.day_ago(Lang::En, day), "Today");
        assert_eq!(CLOCK.day_ago(Lang::En, day - 1), "Yesterday");
        assert_eq!(CLOCK.day_ago(Lang::En, day - 12), "12 days ago");
        assert_eq!(day_number("then"), None);
    }

    #[test]
    fn the_week_moves_with_the_reader() {
        let mut utc = vec![vec![0; 24]; 7];
        utc[6][23] = 5;
        utc[0][0] = 2;
        let here = week_here(&utc, 3600);
        assert_eq!(here[0][0], 5, "Sunday's last hour is Monday's first here");
        assert_eq!(here[0][1], 2);
        assert_eq!(week_here(&utc, -3600)[6][23], 2);
        assert_eq!(week_here(&[], 0), vec![vec![0; 24]; 7]);
    }
}
