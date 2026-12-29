//! In-process adapter for embedded platforms and callers that drive a local simulation.
use super::{DuelHost, GamePreset, HostMessage, PlayerAction, PlayerId, ResumePoint};
use baylee_engine::engine::LoopDetection;
use baylee_engine_local::session::{Game, LocalGame};

/// An embedded game with a record kept by the client. The program's own tables hold it behind a
/// pointer (`in_process`), a test names the one it means.
pub struct LocalHost<G: Game = LocalGame> {
    pub(super) game: G,
    pub(super) live: crate::records::LiveRecord,
}

impl LocalHost {
    /// Legacy enabled-policy constructor for existing local integrations and fixtures.
    #[must_use]
    pub fn new(preset: &GamePreset, seat: PlayerId, names: &[&str]) -> Option<Self> {
        Self::with_detection(preset, seat, names)
    }

    /// Rebuilds an enabled-policy legacy local game.
    ///
    /// # Errors
    /// A malformed record, wrong variant or replay mismatch.
    pub fn resume(
        record: Vec<u8>,
        name: &str,
        seat: PlayerId,
        names: &[String],
    ) -> Result<Self, String> {
        Self::resume_with_detection(record, name, seat, names)
    }
}

impl<D: LoopDetection> LocalHost<LocalGame<D>> {
    /// Limits the house steps in one slice of play.
    #[must_use]
    pub const fn with_pump_budget(mut self, budget: usize) -> Self {
        self.game.set_pump_budget(budget);
        self
    }

    /// Opens an embedded game with the selected loop policy.
    #[must_use]
    pub fn with_detection(preset: &GamePreset, seat: PlayerId, names: &[&str]) -> Option<Self> {
        let name = super::record_name(preset.seed);
        LocalGame::with_detection(preset, seat, names, name).map(Self::begun)
    }

    /// Reconstructs the game before continuing its record.
    ///
    /// # Errors
    /// The saved game or seat is invalid.
    pub fn resume_with_detection(
        record: Vec<u8>,
        name: &str,
        seat: PlayerId,
        names: &[String],
    ) -> Result<Self, String> {
        LocalGame::resume_with_detection(record, name, seat, names).map(Self::resumed)
    }
}

impl<G: Game> LocalHost<G> {
    /// Keeps the record of a game that begins.
    pub(super) fn begun(game: G) -> Self {
        let live = crate::records::LiveRecord::new(game.record_name());
        let mut host = Self { game, live };
        host.keep(0);
        host
    }

    /// Goes on in the record of a game that was rebuilt from it.
    pub(super) fn resumed(game: G) -> Self {
        let live = crate::records::LiveRecord::continuing(game.record_name(), game.record().len());
        Self { game, live }
    }

    /// Hash of the current rules state.
    #[must_use]
    pub fn hash(&self) -> String {
        self.game.hash()
    }

    fn keep(&mut self, from: usize) {
        let record = self.game.record();
        if record[from..]
            .split(|b| *b == b'\n')
            .any(|line| line.starts_with(br#"{"kind":"end""#))
        {
            self.live.finish(record);
        } else {
            self.live.write(record);
        }
    }
}

impl<G: Game + 'static> DuelHost for LocalHost<G> {
    fn poll(&mut self) -> Vec<HostMessage> {
        let from = self.game.record().len();
        let messages = self.game.poll();
        self.keep(from);
        messages
    }
    fn submit(&mut self, action: PlayerAction) {
        let from = self.game.record().len();
        self.game.submit(action);
        self.keep(from);
    }
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        let from = self.game.record().len();
        self.game.seat_setting(setting);
        self.keep(from);
    }
    fn ready(&mut self) {}
    fn own_deck(&self) -> Vec<baylee_core::ids::CardIndex> {
        self.game.own_deck()
    }
    fn seat(&self) -> PlayerId {
        self.game.seat()
    }
    fn local_record(&self) -> Option<&[u8]> {
        Some(self.game.record())
    }
    fn resume_point(&self) -> Option<ResumePoint> {
        Some(self.game.resume_point())
    }
    fn busy(&self) -> bool {
        self.game.busy()
    }
}

impl<G: Game> Drop for LocalHost<G> {
    fn drop(&mut self) {
        self.live.finish(self.game.record());
    }
}
