//! In-process adapter for embedded platforms and callers that drive a local simulation.
use super::{DuelHost, GamePreset, HostMessage, PlayerAction, PlayerId, ResumePoint};
use baylee_engine::engine::{DetectLoops, LoopDetection};
use baylee_engine_local::session::LocalGame;

/// An embedded game with a record kept by the client.
pub struct LocalHost<D: LoopDetection = DetectLoops> {
    pub(super) game: LocalGame<D>,
    pub(super) live: crate::records::LiveRecord,
}

impl<D: LoopDetection> LocalHost<D> {
    /// Installs the local rules engine behind the renderer's non-blocking seam.
    /// Mobile clients run it on one dedicated worker; browser builds retain
    /// the synchronous host until a worker transport is available there.
    /// Desktop callers use [`LocalHost::install`], whose process can be stopped.
    ///
    /// On the worker the house searches as at a hosted table
    /// ([`Self::searching`]). A browser build's house does not: its host
    /// runs on the frame's own thread, where a searched answer would hold
    /// the page for up to a second.
    #[must_use]
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    pub fn into_installed(self) -> crate::InstalledHost {
        #[cfg(not(target_arch = "wasm32"))]
        let host: Box<dyn DuelHost> =
            Box::new(super::background::BackgroundHost::new(self.searching()));
        #[cfg(target_arch = "wasm32")]
        let host: Box<dyn DuelHost> = Box::new(self);
        crate::InstalledHost(host)
    }

    /// Enables the house AI's bounded lookahead.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn searching(mut self) -> Self {
        self.game.enable_search();
        self
    }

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
        let live = crate::records::LiveRecord::new(&name);
        let game = LocalGame::with_detection(preset, seat, names, name)?;
        let mut host = Self { game, live };
        host.keep(0);
        Some(host)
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
        let written = record.len();
        let game = LocalGame::resume_with_detection(record, name, seat, names)?;
        Ok(Self {
            game,
            live: crate::records::LiveRecord::continuing(name, written),
        })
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

impl<D: LoopDetection> DuelHost for LocalHost<D> {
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

impl<D: LoopDetection> Drop for LocalHost<D> {
    fn drop(&mut self) {
        self.live.finish(self.game.record());
    }
}
