//! Where the arrival's cover is taking the player, and how far: the state the
//! duel's poll and the loading veil read and write, below the cover itself
//! (`crate::arrival`, which draws it and stands above the table and the lobby
//! alike).

#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
use baylee_client_core::i18n::Lang;
use baylee_client_core::i18n::{Phrase, Refusal};
use bevy::prelude::*;

/// How long the flight to the table takes, in seconds.
pub const FLIGHT: f64 = baylee_protocol::TABLE_ENTRANCE_MS as f64 / 1000.0;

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
    /// When this journey began, in the app's clock, for its timeout.
    pub since: Option<f64>,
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

    /// Takes the loading progress, `ready` of `total`, and the time left before the table starts, if it is known, at `now`.
    pub fn synchronize(&mut self, ready: u32, total: u32, starts_in: Option<f64>, now: f64) {
        self.ready = ready;
        self.total = total;
        self.departure = starts_in.map(|wait| now + wait);
    }

    /// The journey's state as JSON at `now`, for the dev-control harness.
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    pub fn diagnostic(&self, now: f64) -> serde_json::Value {
        serde_json::json!({
            "destination": match self.destination { Destination::Login => "login", Destination::Table => "table", Destination::Hidden => "hidden" },
            "milestone": self.milestone, "ready": self.ready, "total": self.total,
            "departure": self.departure, "progress": self.progress(now), "error": self.error.as_ref().map(|e| e.text(Lang::En)),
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
        self.departure
            .map_or(0.0, |at| ((now - at) / FLIGHT).clamp(0.0, 1.0) as f32)
    }

    /// Holds the cover at its table preview for the harness while `active`, and lets it go again after.
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    pub fn hold_table_preview(&mut self, active: bool) {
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
