//! Where the arrival's cover is taking the player, and how far: the state the
//! duel's poll and the loading veil read and write, below the cover itself
//! (`crate::arrival`, which draws it and stands above the table and the lobby
//! alike).

#[cfg(feature = "dev-control")]
use baylee_client_core::i18n::Lang;
use baylee_client_core::i18n::{Phrase, Refusal};
use bevy::prelude::*;

/// How long the flight to the table takes, in seconds.
pub const FLIGHT: f64 = baylee_protocol::TABLE_ENTRANCE_MS as f64 / 1000.0;

/// Reading time for the complete table lineup, excluding the portal flight.
const LINEUP_SECONDS: f64 = 5.0;
const SERVER_LEAD: f64 = baylee_protocol::TABLE_ENTRANCE_LEAD_MS as f64 / 1000.0;

/// Where the cover is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    /// The front door, after sign-in.
    Login,
    /// A table.
    Table,
    /// Nowhere: no cover stands.
    Hidden,
}

/// The cover's journey: where to, when it departs, what is ready.
#[derive(Resource)]
pub struct Journey {
    /// Where the journey ends.
    pub destination: Destination,
    /// When the cover departs, in the app's clock, once that is known.
    pub departure: Option<f64>,
    /// How many things are ready.
    pub ready: u32,
    /// How many things there are to ready.
    pub total: u32,
    /// Why the journey cannot go on, if it cannot.
    pub error: Option<Refusal>,
    /// When this journey began, in the app's clock.
    pub since: Option<f64>,
    /// How long it has been under way while the app was there, for its timeout.
    pub waited: f64,
    /// First frame with a settled, visible table roster. Independent of
    /// loading time, later scene revisions and rescheduled departures.
    pub lineup_since: Option<f64>,
    /// A late seat is already on its own decision clock. This is a return
    /// to play, not a second start of the game.
    pub resuming: bool,
    /// How far preparation has come: 0 fonts and art, 1 data, 2 the scene, 3 ready.
    pub milestone: u8,
    /// Counts scene changes, so the preparation starts over when the scene is replaced.
    pub revision: u64,
}

impl Default for Journey {
    fn default() -> Self {
        Self {
            destination: Destination::Hidden,
            departure: None,
            ready: 0,
            total: 0,
            error: None,
            since: None,
            waited: 0.0,
            lineup_since: None,
            resuming: false,
            milestone: 0,
            revision: 0,
        }
    }
}

impl Journey {
    /// Whether a cover stands, that is, the journey has a destination.
    pub fn active(&self) -> bool {
        self.destination != Destination::Hidden
    }

    /// Whether the cover itself is on the move at `now`: the players come in,
    /// or it flies off. What it waits for in between may take minutes.
    pub fn moving(&self, now: f64) -> bool {
        self.active()
            && self.error.is_none()
            && (self
                .lineup_since
                .is_some_and(|shown| now < shown + LINEUP_SECONDS)
                || self.visible_departure().is_some_and(|at| at <= now) && self.progress(now) < 1.0)
    }

    /// Takes the loading progress, `ready` of `total`, and the time left before the table starts, if it is known, at `now`.
    pub fn synchronize(&mut self, ready: u32, total: u32, starts_in: Option<f64>, now: f64) {
        self.ready = ready;
        self.total = total;
        self.departure = starts_in.map(|wait| now + wait);
    }

    /// Hold a fresh network seat at the existing preparation barrier. The
    /// server adds its own lead after the last human seat acknowledges.
    pub fn can_signal_ready(&self, now: f64) -> bool {
        self.lineup_since
            .is_some_and(|shown| now >= shown + (LINEUP_SECONDS - SERVER_LEAD).max(0.0))
    }

    /// Apply the same lower bound to the displayed countdown and the flight.
    /// Local hosts can already have opened their curtain on the first frame.
    pub fn visible_departure(&self) -> Option<f64> {
        let at = self.departure?;
        if self.destination == Destination::Table && !self.resuming {
            Some(at.max(self.lineup_since? + LINEUP_SECONDS))
        } else {
            Some(at)
        }
    }

    /// The journey's state as JSON at `now`, for the dev-control harness.
    #[cfg(feature = "dev-control")]
    pub fn diagnostic(&self, now: f64) -> serde_json::Value {
        serde_json::json!({
            "destination": match self.destination { Destination::Login => "login", Destination::Table => "table", Destination::Hidden => "hidden" },
            "milestone": self.milestone, "ready": self.ready, "total": self.total,
            "departure": self.visible_departure(), "lineup_since": self.lineup_since,
            "lineup_seconds": self.lineup_since.map(|at| (now - at).max(0.0)),
            "progress": self.progress(now), "error": self.error.as_ref().map(|e| e.text(Lang::En)),
        })
    }

    /// Notes that the scene was replaced, so the preparation for it starts over.
    pub fn changed_scene(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// Ends the journey in the refusal `reason`, as the other side worded it, and cancels the departure.
    pub fn fail(&mut self, reason: String) {
        self.error = Some(Refusal::Verbatim(reason));
        self.departure = None;
    }

    /// Ends the journey in the client's own refusal `reason`, and cancels the departure.
    pub fn fail_local(&mut self, reason: Phrase) {
        self.error = Some(Refusal::Said(reason));
        self.departure = None;
    }

    /// How far the cover's flight has come at `now`, from 0 to 1, or 0 before it departs.
    pub fn progress(&self, now: f64) -> f32 {
        let duration = if self.resuming { 0.32 } else { FLIGHT };
        self.visible_departure()
            .map_or(0.0, |at| ((now - at) / duration).clamp(0.0, 1.0) as f32)
    }

    /// Holds the cover at its table preview for the harness while `active`, and lets it go again after.
    #[cfg(feature = "dev-control")]
    pub fn hold_table_preview(&mut self, active: bool) {
        self.resuming = false;
        self.lineup_since = None;
        if active {
            self.destination = Destination::Table;
            self.departure = None;
            self.error = None;
            self.milestone = 2;
            self.ready = 1;
            self.total = 2;
        } else {
            self.destination = Destination::Hidden;
            self.departure = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_seconds_start_at_the_visible_roster_even_with_an_early_curtain() {
        let mut trip = Journey {
            destination: Destination::Table,
            since: Some(1.0),
            departure: Some(2.0),
            ..default()
        };
        assert!(!trip.can_signal_ready(20.0));
        assert!(trip.visible_departure().is_none());
        trip.lineup_since = Some(20.0);
        assert!(!trip.can_signal_ready(23.499));
        assert!(trip.can_signal_ready(23.5));
        assert!(trip.progress(24.999) <= f32::EPSILON);
        assert!(trip.progress(25.1) > 0.0);
        trip.changed_scene();
        trip.synchronize(1, 2, None, 25.2);
        assert!(trip.visible_departure().is_none());
        trip.synchronize(2, 2, Some(1.5), 26.0);
        assert_eq!(trip.visible_departure(), Some(27.5));
        assert!(trip.moving(20.0) && trip.moving(24.9));
        assert!(!trip.moving(26.0), "all there, and waiting");
        assert!(trip.moving(27.5) && !trip.moving(27.5 + FLIGHT));
        trip.fail("cancelled".to_owned());
        assert!(trip.visible_departure().is_none());
        assert!(!trip.moving(20.0));
    }

    #[test]
    fn a_rejoin_with_the_seat_clock_running_only_dissolves_the_cover() {
        let trip = Journey {
            destination: Destination::Table,
            departure: Some(12.),
            resuming: true,
            ..default()
        };
        assert!(trip.progress(12.) < f32::EPSILON);
        assert!((trip.progress(12.16) - 0.5).abs() < 0.001);
        assert!(trip.progress(12.33) > 0.999);
    }

    #[test]
    fn login_does_not_wait_for_a_lineup() {
        let trip = Journey {
            destination: Destination::Login,
            departure: Some(1.0),
            ..default()
        };
        assert!(trip.progress(1.01) > 0.0);
    }
}
