//! Who is wished a happy new year, and when: at midnight whoever is there, and
//! in the days after it whoever comes, once a day.

use super::calendar::Season;
use super::show::Show;

/// The least of the fireworks at midnight that is still worth coming into,
/// in seconds. Whoever finds less of them gets the short ones instead.
const WORTH: f32 = 20.0;

/// The wishes of this run of the client.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Greeting {
    /// The day the client was started on.
    started: i32,
    /// The day of the last wish on this device ([`Season::day`]).
    greeted: Option<i32>,
    /// The show that runs, and where it is.
    runs: Option<(Show, f32)>,
}

impl Greeting {
    /// A client that starts on this day, on a device that last heard a wish on
    /// `greeted`.
    #[must_use]
    pub const fn new(started: i32, greeted: Option<i32>) -> Self {
        Self {
            started,
            greeted,
            runs: None,
        }
    }

    /// The day of the last wish, for the device to keep.
    #[must_use]
    pub const fn greeted(&self) -> Option<i32> {
        self.greeted
    }

    /// The show that runs now and the second it is at.
    #[must_use]
    pub const fn show(&self) -> Option<(Show, f32)> {
        self.runs
    }

    /// Whether a short show is owed on this day: to whoever started the client
    /// on it, and to whoever had it open over midnight and saw nothing of the
    /// turn of the year, because they sat at a table.
    fn owed(&self, season: &Season) -> bool {
        if !season.greets() || self.greeted == Some(season.day) {
            return false;
        }
        // The first day of this year's greetings.
        #[allow(clippy::cast_possible_truncation)] // under a week
        let first = season.day - (season.since / 86_400.0) as i32;
        self.started == season.day || self.greeted.is_none_or(|day| day < first)
    }

    /// Lets time pass in front of somebody (`seen`), or behind a table or a
    /// closed lid. The show at midnight goes by the clock and is where it is
    /// whoever comes; a short one runs from when somebody sees it, and stops
    /// with the season.
    pub fn follow(&mut self, season: &Season, seconds: f32, seen: bool) {
        if !seen {
            // The rest of a short one is not made up for.
            self.runs = None;
            return;
        }
        let running = self.runs.map(|(show, _)| show);
        let midnight = season
            .midnight()
            .filter(|at| running == Some(Show::Midnight) || *at < Show::Midnight.ends() - WORTH);
        if let Some(at) = midnight {
            self.runs = Some((Show::Midnight, at));
            if season.greets() {
                self.greeted = Some(season.day);
            }
            return;
        }
        self.runs = match self.runs {
            Some((Show::Short, at)) if season.greets() => {
                Some((Show::Short, at + seconds.max(0.0))).filter(|(show, at)| *at < show.ends())
            }
            _ if self.owed(season) => {
                self.greeted = Some(season.day);
                Some((Show::Short, Show::Short.begins()))
            }
            _ => None,
        };
    }
}
