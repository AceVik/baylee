//! How much time has gone by, whatever became of the frames.
//!
//! Nothing here adds up frames. A frame can come a minute after the last one:
//! the tab was hidden, the phone had put the app away, the laptop slept.
//! `Time` takes a quarter of a second from such a frame, which is right for an
//! animation and wrong for a clock somebody else keeps.
//!
//! Two clocks are read. The steady one never jumps, but on a Mac, on Linux and
//! on a phone it stands still while the device sleeps. The one on the wall
//! goes on then, but its owner may set it. So the steady one counts, unless
//! the wall's is more than [`SLEPT`] ahead of it since the last frame: then the
//! device slept that long. A wall clock put forward reads as sleep too, and
//! the next view corrects it; one put back changes nothing.

use bevy::prelude::*;
use std::time::Duration;
use web_time::{Instant, SystemTime};

/// How far the wall's clock is ahead, from one frame to the next, when the
/// steady one stood still. Far above what the two differ by when read.
const SLEPT: Duration = Duration::from_secs(1);

/// Two frames this far apart are two visits to the table.
const AWAY: Duration = Duration::from_secs(10);

/// The time line the table's clocks are kept on: it begins with the client,
/// never goes back and leaves nothing out.
#[derive(Resource, Debug, Default)]
pub struct Passing {
    now: Duration,
    step: Duration,
    read: Option<(Instant, SystemTime)>,
}

impl Passing {
    /// The moment this frame began.
    #[must_use]
    pub const fn now(&self) -> Duration {
        self.now
    }

    /// Whether this frame came so late that the table was out of sight. What
    /// its socket brings now may have waited there as long, and says how much
    /// time a player had then ([`lifecycle`](crate::lifecycle)).
    #[must_use]
    pub fn away(&self) -> bool {
        self.step >= AWAY
    }

    /// `steady` and `wall` went by on the two clocks since the last frame. A
    /// wall clock that was put back has no such time.
    fn pass(&mut self, steady: Duration, wall: Option<Duration>) {
        let slept = wall.filter(|wall| *wall > steady + SLEPT);
        self.step = slept.unwrap_or(steady);
        self.now += self.step;
    }
}

/// Reads both clocks and tells the duel's what moment it is, before anything
/// of this frame asks them or sets them anew.
pub(crate) fn tell_the_clocks(mut passing: ResMut<Passing>, duel: Option<ResMut<crate::Duel>>) {
    let read = (Instant::now(), SystemTime::now());
    if let Some((steady, wall)) = passing.read.replace(read) {
        passing.pass(
            read.0.saturating_duration_since(steady),
            read.1.duration_since(wall).ok(),
        );
    }
    if let Some(mut duel) = duel {
        // Past change detection, as `sound::tell_the_cues_the_time` tells the
        // cue queue the time: a clock ticking is not the duel changing, and a
        // write through `DerefMut` reported the whole duel as moved on every
        // frame.
        duel.bypass_change_detection().tell_the_time(passing.now);
    }
}

/// `secs` go by for the table in `world`, without a frame.
#[cfg(test)]
pub(crate) fn later(world: &mut World, secs: f32) {
    world.init_resource::<Passing>();
    let mut passing = world.resource_mut::<Passing>();
    passing.pass(Duration::from_secs_f32(secs), None);
    let now = passing.now;
    let mut duel = world.resource_mut::<crate::Duel>();
    duel.bypass_change_detection().tell_the_time(now);
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

    const FRAME: Duration = Duration::from_millis(16);
    const GAP: Duration = Duration::from_secs(40);

    /// The three ways to lose sight of a table for forty seconds, and what the
    /// two clocks say of each: a hidden tab and an app a phone has put away
    /// (both went on), a laptop that slept (only the wall's did), a wall clock
    /// that was put back.
    #[test]
    fn forty_seconds_away_are_forty_seconds_on_every_clock_of_the_table() {
        for (steady, wall) in [
            (GAP, Some(GAP)),
            (FRAME, Some(GAP)),
            (GAP, None),
            (GAP, Some(Duration::ZERO)),
        ] {
            let mut passing = Passing::default();
            let mut duel = crate::Duel::default();
            passing.pass(FRAME, Some(FRAME));
            duel.tell_the_time(passing.now());
            let me = PlayerId::new(0);
            duel.sync_ranked_clocks(
                me,
                &crate::host::RankedClocks {
                    decisions: [Some(100), None],
                    reconnect: [None, Some(90)],
                    running: true,
                },
            );
            passing.pass(steady, wall);
            duel.tell_the_time(passing.now());
            let shown = [duel.clock.shown(), duel.seat_clocks.shown(me)];
            assert_eq!(shown, [Some(60); 2], "{steady:?} {wall:?}");
            assert!(matches!(
                duel.lost_seats.ranked_banner(me),
                Some(baylee_client_core::lostbanner::Banner::Waiting { secs: 50, .. })
            ));
        }
    }

    /// The two clocks are never read at quite the same moment, and a browser
    /// rounds the wall's: that must not make time.
    #[test]
    fn a_wall_clock_a_little_ahead_adds_nothing() {
        let mut passing = Passing::default();
        for _ in 0..1000 {
            passing.pass(FRAME, Some(FRAME + Duration::from_millis(1)));
        }
        assert_eq!(passing.now(), FRAME * 1000);
    }
}
