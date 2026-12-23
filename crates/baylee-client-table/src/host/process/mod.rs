//! Renderer adapter for the headless engine shipped in this installation.
use super::{DuelHost, GamePreset, HostMessage, PlayerId, ResumePoint};
use baylee_core::ids::CardIndex;
use std::process::Command;

pub(super) use baylee_local_host::engine_command;
pub use baylee_local_host::projection;

/// Where the worker's record goes.
fn kept(name: &str, prefix: Option<usize>) -> Option<baylee_local_host::RecordSink> {
    let mut record = super::record::Record::open(name, prefix)?;
    Some(Box::new(move |chunk| record.accept(chunk)))
}

/// Installs the engine requested by a new table, in a process of its own.
#[must_use]
pub fn install(
    preset: &GamePreset,
    seat: PlayerId,
    names: &[&str],
) -> Option<crate::InstalledHost> {
    ProcessHost::new(preset, seat, names)
        .ok()
        .map(|host| crate::InstalledHost(Box::new(host)))
}

/// Selects the recorded variant and starts its worker, which checks the
/// restart hash before publishing any game state. The reconstruction is
/// asynchronous and failures arrive as a technical closure.
///
/// # Errors
/// The worker could not be started.
pub fn install_resumed(
    record: Vec<u8>,
    name: &str,
    seat: PlayerId,
    names: &[String],
    hash: &str,
) -> Result<crate::InstalledHost, String> {
    ProcessHost::resume(engine_command()?, record, name, seat, names, hash)
        .map(|host| crate::InstalledHost(Box::new(host)))
}

/// A game in an owned engine process, with the renderer's record store.
pub struct ProcessHost(
    baylee_local_host::ProcessHost,
    Option<baylee_client_mcp::seat::Table>,
);

impl Drop for ProcessHost {
    fn drop(&mut self) {
        if let Some(table) = self.1.take() {
            table.close();
        }
    }
}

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
        let writer = kept(&name, None);
        baylee_local_host::ProcessHost::launch(command, preset, seat, names, name, writer)
            .map(|host| Self(host, None))
    }

    /// Install the paired offline agents alongside the renderer's seat.
    ///
    /// # Errors
    /// The local worker or its seat assignments cannot be initialized.
    pub fn with_mcp(
        preset: &GamePreset,
        seat: PlayerId,
        names: &[&str],
        table: baylee_client_mcp::seat::Table,
    ) -> Result<Self, String> {
        let name = super::record_name(preset.seed);
        let writer = kept(&name, None);
        let external = table.external();
        if preset.seats.iter().enumerate().any(|(at, spec)| {
            at != usize::from(seat.get())
                && matches!(spec.controller, baylee_core::preset::SeatController::Open)
                && !external.iter().any(|x| usize::from(x.seat.get()) == at)
        }) {
            return Err("an MCP chair disconnected before the game opened".into());
        }
        table.configure_game(preset);
        let worker = baylee_local_host::ProcessHost::launch_with_external(
            engine_command()?,
            preset,
            seat,
            names,
            name,
            writer,
            &external,
        )?;
        Ok(Self(worker, Some(table)))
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
        let writer = kept(name, Some(record.len()));
        baylee_local_host::ProcessHost::resume(command, record, name, seat, names, hash, writer)
            .map(|host| Self(host, None))
    }

    /// PID of the owned game process while it is running.
    #[must_use]
    pub fn worker_id(&self) -> Option<u32> {
        self.0.worker_id()
    }
}

impl DuelHost for ProcessHost {
    fn poll(&mut self) -> Vec<HostMessage> {
        use baylee_client_mcp::seat::Command;
        let Some(table) = self.1.as_ref() else {
            return self.0.poll();
        };
        let (human, external) = self.0.poll_with_external();
        if human
            .iter()
            .any(|m| matches!(m, HostMessage::Interrupted | HostMessage::Closed(_)))
        {
            if let Some(table) = self.1.take() {
                table.close();
            }
            return human;
        }
        table.events(external);
        let mut queued = table.commands().into_iter();
        while let Some(command) = queued.next() {
            let result = match &command {
                Command::Submit {
                    seat,
                    generation,
                    decision,
                    request,
                    action,
                } => {
                    self.0
                        .submit_external(*seat, *generation, *decision, *request, action.clone())
                }
                Command::Replace {
                    seat,
                    generation,
                    next_generation,
                } => self
                    .0
                    .replace_external(*seat, *generation, *next_generation),
            };
            if result.is_err() {
                for deferred in queued.rev() {
                    table.requeue(deferred);
                }
                table.requeue(command);
                break;
            }
        }
        human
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
        // The ordinary restart screen can restore only the renderer. The
        // replay is retained, and any future paired restart needs fresh grants.
        if self.1.is_some() {
            None
        } else {
            self.0.resume_point()
        }
    }
    fn busy(&self) -> bool {
        self.0.busy()
    }
}
