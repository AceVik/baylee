//! What of the ring goes to the store: errors and warnings, each level with a
//! share of the day and each part with a share of that, so that a day of one
//! part's warnings leaves room for everything else that goes wrong.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use baylee_db::manage::log::{self, LONGEST};
use time::{Date, OffsetDateTime};

use super::{ERROR, LOG, Line, WARN, micros, moment};
use crate::faults;

/// How often what is grave is written, and how many lines of a level at once.
const EVERY: Duration = Duration::from_secs(5);
/// A store that refused them is left alone for twice as long each time, and for
/// this long at most.
const RARELY: Duration = Duration::from_secs(600);
pub(super) const AT_ONCE: usize = 100;
/// How many lines of a level are kept of one day, and how many of one part. The
/// rest is in the ring, and counted ([`faults`]).
const A_DAY: usize = 10_000;
const A_PART: [(u8, usize); 2] = [(ERROR, 2_000), (WARN, 1_000)];
/// What stands behind the last line of a part that the day has room for.
const LAST: &str = " (this part's last line that is kept today)";

/// What was kept of a day.
#[derive(Clone, Debug, Default)]
pub(super) struct Today {
    day: Option<Date>,
    levels: BTreeMap<u8, usize>,
    parts: BTreeMap<(u8, Arc<str>), usize>,
}

impl Today {
    /// Those of `lines` there is room for on `day`.
    pub(super) fn room(&mut self, day: Date, lines: &[Line]) -> Vec<log::Line> {
        if self.day != Some(day) {
            *self = Self {
                day: Some(day),
                ..Self::default()
            };
        }
        let mut kept = Vec::with_capacity(lines.len());
        for line in lines {
            let most = A_PART.iter().find(|(level, _)| *level == line.level);
            let Some((_, most)) = most else {
                continue;
            };
            let level = self.levels.entry(line.level).or_default();
            let part = self.parts.entry((line.level, Arc::clone(&line.part)));
            let part = part.or_default();
            if *level >= A_DAY || *part >= *most {
                continue;
            }
            let Some(mut stored) = stored(line) else {
                continue;
            };
            *level += 1;
            *part += 1;
            if *part == *most {
                let room = LONGEST - LAST.chars().count();
                stored.said = stored.said.chars().take(room).collect();
                stored.said.push_str(LAST);
            }
            kept.push(stored);
        }
        kept
    }
}

fn stored(line: &Line) -> Option<log::Line> {
    Some(log::Line {
        at: moment(line.at)?,
        level: line.level.into(),
        part: line.part.chars().take(80).collect(),
        said: line.said.to_string(),
    })
}

/// How long until the next try, after one that waited for `waited`.
fn next(waited: Duration, went_well: bool) -> Duration {
    if went_well {
        EVERY
    } else {
        (waited * 2).min(RARELY)
    }
}

/// Writes what is grave to the store, and what went wrong to its day, for as
/// long as the process runs.
pub(super) fn spawn(state: crate::Shared) {
    tokio::spawn(async move {
        let mut today = Today::default();
        let (mut wait, mut well) = (EVERY, true);
        loop {
            let wrote = write(&state, &mut today).await;
            let wrote = faults::write(&state).await.and(wrote);
            // Told once, and here alone: a line about it would be the next one
            // that cannot be written.
            if let Err(why) = &wrote
                && well
            {
                tracing::warn!("warnings and errors cannot be kept in the store: {why}");
            }
            well = wrote.is_ok();
            wait = next(wait, well);
            tokio::time::sleep(wait).await;
        }
    });
}

/// Writes what is left when the gateway stops; a store that is away holds that
/// up for no longer than a moment.
pub(crate) async fn settle(state: &crate::Shared) {
    LOG.lock().tell_all(micros());
    let mut today = Today::default();
    let writes = async {
        let lines = write(state, &mut today).await;
        faults::write(state).await.and(lines)
    };
    let _ = tokio::time::timeout(Duration::from_secs(2), writes).await;
}

/// Writes the next lines of each level, as far as the day has room for them.
async fn write(state: &crate::Shared, today: &mut Today) -> Result<(), sea_orm::DbErr> {
    LOG.lock().tell(micros());
    for level in [ERROR, WARN] {
        let lines = LOG.lock().unwritten(level);
        let Some(last) = lines.last().map(|line| line.at) else {
            continue;
        };
        let mut then = today.clone();
        let kept = then.room(OffsetDateTime::now_utc().date(), &lines);
        if !kept.is_empty() {
            log::keep(&state.db, &kept).await?;
        }
        *today = then;
        LOG.lock().wrote(level, last);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_that_warns_all_day_leaves_room_for_the_others() {
        let day = OffsetDateTime::from_unix_timestamp(1_800_000_000).unwrap();
        let of = |level, part: &str, at| Line {
            at,
            level,
            part: part.into(),
            said: "x".repeat(LONGEST).into(),
        };
        let mut today = Today::default();
        let flood: Vec<Line> = (0..3_000).map(|n| of(WARN, "a", n)).collect();
        let kept = today.room(day.date(), &flood);
        assert_eq!(kept.len(), 1_000);
        assert!(!kept[998].said.ends_with(LAST) && kept[999].said.ends_with(LAST));
        assert_eq!(kept[999].said.chars().count(), LONGEST);
        // More parts than there are shares.
        for part in 0..20 {
            let flood: Vec<Line> = (0..1_000)
                .map(|n| of(WARN, &format!("p{part}"), n))
                .collect();
            today.room(day.date(), &flood);
        }
        assert_eq!(today.levels[&WARN], A_DAY);
        assert!(today.room(day.date(), &[of(WARN, "z", 1)]).is_empty());
        assert_eq!(today.room(day.date(), &[of(ERROR, "a", 1)]).len(), 1);
        // And the next day has all of it again.
        let next = day.date().next_day().unwrap();
        assert_eq!(today.room(next, &[of(WARN, "a", 1)]).len(), 1);
    }

    #[test]
    fn a_store_that_refuses_is_asked_less_and_less() {
        let mut waits = vec![EVERY];
        for _ in 0..9 {
            waits.push(next(*waits.last().unwrap(), false));
        }
        let secs: Vec<u64> = waits.iter().map(Duration::as_secs).collect();
        assert_eq!(secs, [5, 10, 20, 40, 80, 160, 320, 600, 600, 600]);
        assert_eq!(next(RARELY, true), EVERY);
    }
}
