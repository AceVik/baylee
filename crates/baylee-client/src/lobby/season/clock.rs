//! What time it is for the season: the player's own clock, or, in a
//! development build, the moment a picture is wanted of.

use crate::wallclock;
use baylee_client_core::season::{Civil, civil};
use bevy::prelude::*;

/// How often the platform is asked how far from UTC it stands: the zone
/// changes when somebody travels, twice a year, and never in between.
const ASK_ZONE: f64 = 5.0;

/// The clock on the wall.
#[derive(Resource, Default)]
pub(crate) struct Clock {
    /// Seconds east of UTC, as last heard, and when that was.
    zone: Option<(i32, f64)>,
    #[cfg(any(test, feature = "dev-control"))]
    set: Option<Set>,
}

/// A clock somebody set, and the harness's own time when they did.
#[cfg(any(test, feature = "dev-control"))]
#[derive(Clone, Copy)]
struct Set {
    to: Civil,
    at: f64,
}

impl Clock {
    /// The date and time now. `seconds` is how long the client has run. Where
    /// the platform does not say its zone, the last one heard holds, and UTC
    /// if none was.
    pub(super) fn now(&mut self, seconds: f64) -> Option<Civil> {
        #[cfg(any(test, feature = "dev-control"))]
        if let Some(set) = self.set {
            let gone = time::Duration::seconds_f64((seconds - set.at).max(0.0));
            return set.to.checked_add(gone);
        }
        let unix = wallclock::unix_ms();
        if self
            .zone
            .is_none_or(|(_, asked)| (seconds - asked).abs() >= ASK_ZONE)
        {
            let heard = wallclock::offset_at(unix.div_euclid(1000));
            let last = self.zone.map_or(0, |(zone, _)| zone);
            self.zone = Some((heard.unwrap_or(last), seconds));
        }
        civil(unix, self.zone.map_or(0, |(zone, _)| zone))
    }

    /// Whether somebody set it: what it shows then is never kept.
    #[allow(clippy::unused_self)] // a shipped client's own clock is the only one
    pub(super) const fn pretended(&self) -> bool {
        #[cfg(any(test, feature = "dev-control"))]
        return self.set.is_some();
        #[cfg(not(any(test, feature = "dev-control")))]
        false
    }

    /// Sets it, or gives it back.
    #[cfg(any(test, feature = "dev-control"))]
    pub(super) fn set(&mut self, to: Option<Civil>, seconds: f64) {
        self.set = to.map(|to| Set { to, at: seconds });
    }
}
