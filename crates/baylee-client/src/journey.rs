//! Where the arrival's cover is taking the player, and how far: the state the
//! duel's poll and the loading veil read and write, below the cover itself
//! (`crate::arrival`, which draws it and stands above the table and the lobby
//! alike).

#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
use baylee_client_core::i18n::Lang;
use baylee_client_core::i18n::{Phrase, Refusal};
use bevy::prelude::*;

/// How long the flight to the table takes, in seconds.
pub(crate) const FLIGHT: f64 = baylee_protocol::TABLE_ENTRANCE_MS as f64 / 1000.0;

/// Where the cover is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    /// The front door, after sign-in.
    Login,
    /// A table.
    Table,
    /// Nowhere: no cover stands.
    Hidden,
}

/// The cover's journey: where to, when it departs, what is ready.
#[derive(Resource)]
pub(crate) struct Journey {
    pub(crate) destination: Destination,
    pub(crate) departure: Option<f64>,
    pub(crate) ready: u32,
    pub(crate) total: u32,
    pub(crate) error: Option<Refusal>,
    pub(crate) since: Option<f64>,
    pub(crate) milestone: u8,
    pub(crate) revision: u64,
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
    pub(crate) fn active(&self) -> bool {
        self.destination != Destination::Hidden
    }

    pub(crate) fn synchronize(&mut self, ready: u32, total: u32, starts_in: Option<f64>, now: f64) {
        self.ready = ready;
        self.total = total;
        self.departure = starts_in.map(|wait| now + wait);
    }

    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    pub(crate) fn diagnostic(&self, now: f64) -> serde_json::Value {
        serde_json::json!({
            "destination": match self.destination { Destination::Login => "login", Destination::Table => "table", Destination::Hidden => "hidden" },
            "milestone": self.milestone, "ready": self.ready, "total": self.total,
            "departure": self.departure, "progress": self.progress(now), "error": self.error.as_ref().map(|e| e.text(Lang::En)),
        })
    }

    pub(crate) fn changed_scene(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn fail(&mut self, reason: String) {
        self.error = Some(Refusal::Verbatim(reason));
        self.departure = None;
    }

    pub(crate) fn fail_local(&mut self, reason: Phrase) {
        self.error = Some(Refusal::Said(reason));
        self.departure = None;
    }

    pub(crate) fn progress(&self, now: f64) -> f32 {
        self.departure
            .map_or(0.0, |at| ((now - at) / FLIGHT).clamp(0.0, 1.0) as f32)
    }

    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    pub(crate) fn hold_table_preview(&mut self, active: bool) {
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
