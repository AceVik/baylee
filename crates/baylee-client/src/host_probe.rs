//! Spike only (web-account, 28.12.2026), never merged: a house table played in
//! a second instance of this module, inside a worker, for what it holds in
//! memory and how long an answer takes there.
#![allow(unsafe_code)] // `wasm_bindgen`'s generated glue
#![allow(missing_docs, missing_debug_implementations, clippy::pedantic)]
use baylee_core::{
    ids::PlayerId,
    preset::{AIProfile, SeatController},
};
use baylee_engine::choice::Pending;
use baylee_engine_local::session::LocalGame;
use wasm_bindgen::prelude::*;

const DECKS: &str = include_str!("../../../data/acceptance-decks.txt");
const NEAR: PlayerId = PlayerId::new(0);

/// One table: the house opposite, and the house's own answers played for the
/// near seat the way a person's would arrive, one message at a time.
#[wasm_bindgen]
pub struct HostProbe(LocalGame);

#[wasm_bindgen]
impl HostProbe {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, search: bool) -> Option<HostProbe> {
        // `host::demo_duel`, which the shipped client leaves out.
        let near = baylee_cards::decks::load_acceptance(DECKS, "Allytifact").ok()?;
        let far = baylee_cards::decks::load_acceptance(DECKS, "Victory").ok()?;
        let mut preset = baylee_cards::decks::preset_for(u64::from(seed), &near, &far);
        preset.seats[0].controller = SeatController::Open;
        preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
        preset.seats[1].controller = SeatController::Ai(AIProfile::EXPERT);
        let mut game =
            LocalGame::with_detection(&preset, NEAR, &["You", "House AI"], "probe".into())?;
        if search {
            game.enable_search();
        }
        Some(Self(game))
    }

    /// One step, as a worker's message loop would take it: a slice of the
    /// house's, or the near seat's next answer. `false` once the game is over.
    pub fn step(&mut self) -> bool {
        let _ = self.0.poll();
        if self.0.session().needs_pump() {
            return true;
        }
        if matches!(self.0.session().pending(), Pending::GameOver(_)) {
            return false;
        }
        let Some(action) = self.0.session().house_action(NEAR) else {
            return false;
        };
        self.0.submit(action);
        true
    }

    pub fn turn(&self) -> u32 {
        self.0.session().state().turn.number
    }

    pub fn over(&self) -> bool {
        matches!(self.0.session().pending(), Pending::GameOver(_))
    }

    pub fn hash(&self) -> String {
        self.0.hash()
    }

    pub fn record_bytes(&self) -> usize {
        self.0.record().len()
    }

    /// Questions asked, searched, and given up by the wall clock.
    pub fn searched(&self) -> Vec<f64> {
        let stats = self.0.session().foresight_stats();
        [stats.asked, stats.searched, stats.walled]
            .map(|n| n as f64)
            .to_vec()
    }
}
