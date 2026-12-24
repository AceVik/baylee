//! The holidays in the lobby: what the tavern looks and sounds like on this
//! day, and how one look passes into the next.
//!
//! [`Season::at`] says everything the clock decides, as a pure function of the
//! date and time on the player's own wall: the look, the countdown to the new
//! year, how far the fireworks at midnight have come. [`Shown`] is what is on
//! the screen: it follows the season with a dissolve, so that a boundary passed
//! in front of a player, a machine that wakes up behind one and a clock that is
//! set are never a cut. [`show`] is the fireworks' programme, [`greeting`] who
//! gets the short one, [`lights`] what shines on the tree, and [`place`] where
//! each thing stands in a window.
//!
//! Nothing here reads a clock, a file or a random number.

mod calendar;
pub mod gilding;
pub mod greeting;
pub mod lights;
pub mod place;
pub mod show;
mod shown;

pub use calendar::{COUNTDOWN_FROM, Countdown, LARGE_FROM, Look, Season, TURN};
pub use shown::{Counting, Shown};

/// The date and time of day on the player's wall.
pub type Civil = time::PrimitiveDateTime;

/// What the clock on the wall says at this moment of Unix time, this many
/// seconds east of UTC. `None` past the years the calendar can name.
#[must_use]
pub fn civil(unix_ms: i64, offset: i32) -> Option<Civil> {
    let utc = time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(unix_ms) * 1_000_000);
    let offset = time::UtcOffset::from_whole_seconds(offset).ok()?;
    let there = utc.ok()?.checked_to_offset(offset)?;
    Some(Civil::new(there.date(), there.time()))
}

/// Reads `2026-12-31T23:59:50`, with or without a fraction of the second: the
/// time a test or a picture stands at.
#[must_use]
pub fn read(text: &str) -> Option<Civil> {
    let (date, clock) = text.trim().split_once(['T', ' '])?;
    let mut date = date.splitn(3, '-');
    let year = date.next()?.parse().ok()?;
    let month = date.next()?.parse::<u8>().ok()?;
    let day = date.next()?.parse().ok()?;
    let date = time::Date::from_calendar_date(year, month.try_into().ok()?, day).ok()?;
    let (clock, fraction) = clock.split_once('.').unwrap_or((clock, ""));
    let mut clock = clock.splitn(3, ':').map(str::parse::<u8>);
    let (hour, minute) = (clock.next()?.ok()?, clock.next()?.ok()?);
    let second = clock.next().unwrap_or(Ok(0)).ok()?;
    let milli = format!("{fraction:0<3}").get(..3)?.parse().ok()?;
    let time = time::Time::from_hms_milli(hour, minute, second, milli).ok()?;
    Some(Civil::new(date, time))
}

#[cfg(test)]
mod tests;
