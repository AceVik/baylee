//! What the clock on the wall says of the season.

use super::Civil;
use super::show::Show;

/// What the tavern is dressed in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Look {
    /// As it is all the year.
    #[default]
    Plain,
    /// The tree and its lights.
    Christmas,
    /// The first days of the year.
    NewYear,
}

impl Look {
    /// Every look, in the order [`Look::index`] counts them.
    pub const ALL: [Self; 3] = [Self::Plain, Self::Christmas, Self::NewYear];

    /// Its place in a table of all.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Whether there is snow and frost: for as long as a tree stands.
    #[must_use]
    pub const fn snows(self) -> bool {
        !matches!(self, Self::Plain)
    }
}

/// The days of the year on which the look changes, each at midnight, in the
/// order of the year. A holiday that moves with the moon would come in here
/// with the years it falls on.
const TURNS: [(time::Month, u8, Look); 3] = [
    (time::Month::January, 1, Look::NewYear),
    (time::Month::January, 7, Look::Plain),
    (time::Month::December, 1, Look::Christmas),
];

/// Seconds one look takes to pass into the next.
pub const TURN: f32 = 8.0;

/// The hour of New Year's Eve from which the countdown hangs in the room.
pub const COUNTDOWN_FROM: u8 = 6;

/// Seconds before midnight from which the countdown stands large.
pub const LARGE_FROM: f64 = 600.0;

/// How long until the new year, as the countdown says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Countdown {
    /// Hours and minutes. The minute that has begun counts, as on a parking
    /// meter: it never says that no time is left while some is.
    Hours(u8, u8),
    /// Less than an hour.
    Minutes(u8),
    /// The last minute.
    Seconds(u8),
}

impl Countdown {
    /// What the countdown says with this many seconds to go.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // under a day
    fn of(left: f64) -> Self {
        let seconds = left.ceil().clamp(0.0, 86_400.0) as u32;
        if seconds <= 60 {
            return Self::Seconds(seconds as u8);
        }
        let minutes = seconds.div_ceil(60);
        if minutes < 60 {
            Self::Minutes(minutes as u8)
        } else {
            Self::Hours((minutes / 60) as u8, (minutes % 60) as u8)
        }
    }
}

/// Everything the clock decides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Season {
    /// The look of this day.
    pub look: Look,
    /// The look before it.
    pub before: Look,
    /// Seconds since this look began.
    pub since: f64,
    /// Seconds until the next one begins, and which it is.
    pub next: (f64, Look),
    /// Seconds to the new year, while the countdown hangs in the room.
    left: Option<f64>,
    /// The day, counted from a fixed one.
    pub day: i32,
    /// The year that begins or has begun.
    pub year: i32,
}

/// Seconds from one moment on the wall to another.
fn between(from: Civil, to: Civil) -> f64 {
    (to - from).as_seconds_f64()
}

/// Midnight at the start of this day.
fn midnight(year: i32, month: time::Month, day: u8) -> Option<Civil> {
    let date = time::Date::from_calendar_date(year, month, day).ok()?;
    Some(Civil::new(date, time::Time::MIDNIGHT))
}

impl Season {
    /// The season at this moment on the player's wall.
    #[must_use]
    pub fn at(now: Civil) -> Self {
        let year = now.year();
        let turns = |year| {
            TURNS
                .iter()
                .filter_map(move |&(month, day, look)| Some((midnight(year, month, day)?, look)))
        };
        // The turns of three years hold two before any moment and one after.
        let (mut before, mut look, mut from) = (Look::Plain, Look::Plain, now);
        let mut next = (f64::INFINITY, Look::Plain);
        for (at, to) in [year - 1, year, year + 1].into_iter().flat_map(turns) {
            if at > now {
                next = (between(now, at), to);
                break;
            }
            (before, look, from) = (look, to, at);
        }
        let eve = now.month() == time::Month::December && now.day() == 31;
        let new_year = midnight(year + 1, time::Month::January, 1);
        let left = new_year.map(|at| between(now, at));
        Self {
            look,
            before,
            since: between(from, now),
            next,
            left: left.filter(|_| eve && now.hour() >= COUNTDOWN_FROM),
            day: now.date().to_julian_day(),
            year: if now.month() == time::Month::January {
                year
            } else {
                year + 1
            },
        }
    }

    /// How far the dissolve into this look has come, 0 to 1, for somebody who
    /// watched it from its first moment.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // between 0 and 1
    pub fn turned(&self) -> f32 {
        (self.since / f64::from(TURN)).clamp(0.0, 1.0) as f32
    }

    /// What the countdown says, while it hangs in the room.
    #[must_use]
    pub fn countdown(&self) -> Option<Countdown> {
        self.left.map(Countdown::of)
    }

    /// Whether the countdown stands large.
    #[must_use]
    pub fn large(&self) -> bool {
        self.left.is_some_and(|left| left <= LARGE_FROM)
    }

    /// Where the fireworks of midnight are, in seconds from the stroke of
    /// twelve: a little under nothing while the first rockets rise. `None`
    /// before and after them.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // minutes
    pub fn midnight(&self) -> Option<f32> {
        let at = match (self.look, self.left) {
            (Look::NewYear, _) => self.since as f32,
            (_, Some(left)) => -left as f32,
            _ => return None,
        };
        (at >= Show::Midnight.begins() && at < Show::Midnight.ends()).then_some(at)
    }

    /// Whether this is one of the days on which people wish each other a happy
    /// new year.
    #[must_use]
    pub fn greets(&self) -> bool {
        self.look == Look::NewYear
    }
}
