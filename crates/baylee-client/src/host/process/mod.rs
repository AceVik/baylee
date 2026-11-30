//! Renderer adapter for the headless engine shipped in this installation.
use super::{DuelHost, GamePreset, HostMessage, PlayerId, ResumePoint};
use baylee_core::ids::CardIndex;
use std::process::Command;

pub(super) use baylee_local_host::engine_command;
pub use baylee_local_host::projection;
mod record;

/// A game in an owned engine process, with the renderer's record store.
pub struct ProcessHost(baylee_local_host::ProcessHost);

impl ProcessHost {
    /// Starts the engine shipped beside this renderer.
    ///
    /// # Errors
    /// The executable cannot be located or the supervisor cannot start.
    pub fn new(preset: &GamePreset, seat: PlayerId, names: &[&str]) -> Result<Self, String> {
        Self::launch(engine_command()?, preset, seat, names)
    }

    /// Runs a trusted local engine for a new game.
    ///
    /// # Errors
    /// The preset is invalid or the supervisor cannot start.
    pub fn launch(
        command: Command,
        preset: &GamePreset,
        seat: PlayerId,
        names: &[&str],
    ) -> Result<Self, String> {
        let name = super::record_name(preset.seed);
        let writer = record::Record::open(&name, None);
        baylee_local_host::ProcessHost::launch(command, preset, seat, names, name, writer).map(Self)
    }

    /// Reconstructs the kept game in its engine process.
    ///
    /// # Errors
    /// The record is invalid or the supervisor cannot start.
    pub fn resume(
        command: Command,
        record: Vec<u8>,
        name: &str,
        seat: PlayerId,
        names: &[String],
        hash: &str,
    ) -> Result<Self, String> {
        let writer = record::Record::open(name, Some(record.len()));
        baylee_local_host::ProcessHost::resume(command, record, name, seat, names, hash, writer)
            .map(Self)
    }

    /// PID of the owned game process while it is running.
    #[must_use]
    pub fn worker_id(&self) -> Option<u32> {
        self.0.worker_id()
    }
}

impl DuelHost for ProcessHost {
    fn poll(&mut self) -> Vec<HostMessage> {
        self.0.poll()
    }
    fn submit(&mut self, action: baylee_engine::choice::PlayerAction) {
        self.0.submit(action);
    }
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        self.0.seat_setting(setting);
    }
    fn ready(&mut self) {}
    fn seat(&self) -> PlayerId {
        self.0.seat()
    }
    fn own_deck(&self) -> Vec<CardIndex> {
        self.0.own_deck()
    }
    fn local_record(&self) -> Option<&[u8]> {
        Some(self.0.record())
    }
    fn resume_point(&self) -> Option<ResumePoint> {
        self.0.resume_point()
    }
    fn busy(&self) -> bool {
        self.0.busy()
    }
}
