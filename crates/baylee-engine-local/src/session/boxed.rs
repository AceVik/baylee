//! A local game behind one pointer, whichever loop capability it has.
use super::LocalGame;
use baylee_core::{
    ids::{CardIndex, PlayerId},
    preset::{GamePreset, LoopPolicy},
};
use baylee_engine::{
    choice::PlayerAction,
    engine::{DetectLoops, LoopDetection, NoLoopDetection},
};
use baylee_local_link::{HostMessage, ResumePoint};

/// What a host asks of its game.
///
/// [`open`] and [`reopen`] hand one out. A crate that names `LocalGame<D>` itself compiles the
/// rules for `D` once more, beside the copy this crate's replays need: that was 4 MB of the
/// browser's module.
#[allow(missing_docs)] // each is `LocalGame`'s of the same name
pub trait Game: Send + Sync {
    fn poll(&mut self) -> Vec<HostMessage>;
    fn submit(&mut self, action: PlayerAction);
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting);
    fn own_deck(&self) -> Vec<CardIndex>;
    fn seat(&self) -> PlayerId;
    fn record(&self) -> &[u8];
    fn record_name(&self) -> &str;
    fn resume_point(&self) -> ResumePoint;
    fn hash(&self) -> String;
    fn busy(&self) -> bool;
    // PLATFORM(browser): as `LocalGame::enable_search`.
    #[cfg(not(target_arch = "wasm32"))]
    fn enable_search(&mut self);
}

impl<D: LoopDetection> Game for LocalGame<D> {
    fn poll(&mut self) -> Vec<HostMessage> {
        Self::poll(self)
    }
    fn submit(&mut self, action: PlayerAction) {
        Self::submit(self, action);
    }
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        Self::seat_setting(self, setting);
    }
    fn own_deck(&self) -> Vec<CardIndex> {
        Self::own_deck(self)
    }
    fn seat(&self) -> PlayerId {
        Self::seat(self)
    }
    fn record(&self) -> &[u8] {
        Self::record(self)
    }
    fn record_name(&self) -> &str {
        Self::record_name(self)
    }
    fn resume_point(&self) -> ResumePoint {
        Self::resume_point(self)
    }
    fn hash(&self) -> String {
        Self::hash(self)
    }
    fn busy(&self) -> bool {
        Self::busy(self)
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn enable_search(&mut self) {
        Self::enable_search(self);
    }
}

impl Game for Box<dyn Game> {
    fn poll(&mut self) -> Vec<HostMessage> {
        (**self).poll()
    }
    fn submit(&mut self, action: PlayerAction) {
        (**self).submit(action);
    }
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        (**self).seat_setting(setting);
    }
    fn own_deck(&self) -> Vec<CardIndex> {
        (**self).own_deck()
    }
    fn seat(&self) -> PlayerId {
        (**self).seat()
    }
    fn record(&self) -> &[u8] {
        (**self).record()
    }
    fn record_name(&self) -> &str {
        (**self).record_name()
    }
    fn resume_point(&self) -> ResumePoint {
        (**self).resume_point()
    }
    fn hash(&self) -> String {
        (**self).hash()
    }
    fn busy(&self) -> bool {
        (**self).busy()
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn enable_search(&mut self) {
        (**self).enable_search();
    }
}

/// [`LocalGame::with_detection`] with the capability the preset asks for.
#[must_use]
pub fn open(
    preset: &GamePreset,
    seat: PlayerId,
    names: &[&str],
    record_name: String,
) -> Option<Box<dyn Game>> {
    Some(match preset.house_rules.loop_policy {
        LoopPolicy::Off => Box::new(LocalGame::<NoLoopDetection>::with_detection(
            preset,
            seat,
            names,
            record_name,
        )?),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            Box::new(LocalGame::<DetectLoops>::with_detection(
                preset,
                seat,
                names,
                record_name,
            )?)
        }
    })
}

/// [`LocalGame::resume_with_detection`] with the capability the record was played with.
///
/// # Errors
/// A malformed record, or one that does not rebuild its game.
pub fn reopen(
    record: Vec<u8>,
    record_name: &str,
    seat: PlayerId,
    names: &[String],
) -> Result<Box<dyn Game>, String> {
    let policy = baylee_local_link::wire::recorded_preset(&record)?
        .house_rules
        .loop_policy;
    Ok(match policy {
        LoopPolicy::Off => Box::new(LocalGame::<NoLoopDetection>::resume_with_detection(
            record,
            record_name,
            seat,
            names,
        )?),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => Box::new(
            LocalGame::<DetectLoops>::resume_with_detection(record, record_name, seat, names)?,
        ),
    })
}
