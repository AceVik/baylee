//! Killable desktop local games over inherited private pipes. The renderer
//! never waits for rules work, I/O, process exit or replay reconstruction.
//! The child is the headless engine shipped beside the renderer.
use baylee_core::ids::CardIndex;
use baylee_core::{ids::PlayerId, preset::GamePreset};
use baylee_local_link::{HostMessage, ResumePoint};
use std::{
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
};
use tokio::sync::{mpsc, oneshot};
use wire::{Bootstrap, Initial, Input, Reply};

pub mod projection;
mod supervisor;
use baylee_local_link::wire;

/// Resolves the worker solely within this installation or update generation.
///
/// # Errors
/// The current executable has no parent directory.
pub fn engine_command() -> Result<Command, String> {
    let exe = std::env::current_exe().map_err(|_| "the client executable is unavailable")?;
    let folder = exe.parent().ok_or("the client directory is unavailable")?;
    Ok(Command::new(folder.join(format!(
        "baylee-engine-local{}",
        std::env::consts::EXE_SUFFIX
    ))))
}

/// Checks the installed renderer's engine using both local protocol variants.
///
/// # Errors
/// The sibling is missing, failed to answer, or has a different contract.
pub fn check_engine() -> Result<(), String> {
    use baylee_core::preset::LoopPolicy;
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| "the local supervisor could not start")?
        .block_on(async {
            supervisor::check(LoopPolicy::Off).await?;
            supervisor::check(LoopPolicy::CompRulesDraw).await
        })
}

/// Receives bounded record chunks on the supervisor thread.
pub type RecordSink = Box<dyn FnMut(&[u8]) -> Result<(), String> + Send>;

/// Non-blocking renderer adapter for one owned desktop engine process.
pub struct ProcessHost {
    inputs: mpsc::Sender<Input>,
    replies: Mutex<mpsc::Receiver<Reply>>,
    stop: Option<oneshot::Sender<()>>,
    pid: Arc<AtomicU32>,
    seat: PlayerId,
    deck: Vec<CardIndex>,
    record: Vec<u8>,
    resume: Option<ResumePoint>,
    outstanding: usize,
    failed: bool,
    refusal: bool,
}

impl ProcessHost {
    /// Embeds a trusted, locally chosen engine executable. This is a local
    /// application integration seam, never a path received over the network.
    /// The helper must prove its exact contract before publishing any state.
    ///
    /// # Errors
    /// Invalid setup or the supervisor thread cannot start. Child startup and
    /// rules failures arrive asynchronously as `HostMessage::Interrupted`.
    pub fn launch(
        command: Command,
        preset: &GamePreset,
        seat: PlayerId,
        names: &[&str],
        name: String,
        writer: Option<RecordSink>,
    ) -> Result<Self, String> {
        let initial = Initial::New {
            preset: serde_json::to_vec(preset)
                .map_err(|_| "the local setup could not be encoded")?,
            name,
        };
        Self::start(
            command,
            preset,
            seat,
            names.iter().map(|n| (*n).into()).collect(),
            initial,
            writer,
        )
    }

    /// Reconstructs a kept game in an owned process. The hash is checked there
    /// before any game state reaches the renderer.
    ///
    /// # Errors
    /// The record header is invalid or the supervisor cannot be scheduled.
    pub fn resume(
        command: Command,
        record: Vec<u8>,
        name: &str,
        seat: PlayerId,
        names: &[String],
        hash: &str,
        writer: Option<RecordSink>,
    ) -> Result<Self, String> {
        if record.len() > baylee_client_core::bugreport::MAX_INFLATED_BYTES {
            return Err("the local record is too large".into());
        }
        let preset = wire::recorded_preset(&record)?;
        Self::start(
            command,
            &preset,
            seat,
            names.to_vec(),
            Initial::Resume {
                record,
                name: name.into(),
                hash: hash.into(),
            },
            writer,
        )
    }

    fn start(
        command: Command,
        preset: &GamePreset,
        seat: PlayerId,
        names: Vec<String>,
        initial: Initial,
        writer: Option<RecordSink>,
    ) -> Result<Self, String> {
        if command.get_args().next().is_some() {
            return Err("the local engine command must have no arguments".into());
        }
        if usize::from(seat.get()) >= preset.seats.len() || names.len() != preset.seats.len() {
            return Err("the local seat configuration is invalid".into());
        }
        let initial = Bootstrap {
            initial,
            seat,
            names,
        };
        let (inputs, input) = mpsc::channel(8);
        let (output, replies) = mpsc::channel(1);
        let (stop, stopped) = oneshot::channel();
        let pid = Arc::new(AtomicU32::new(0));
        supervisor::spawn(
            command,
            initial,
            input,
            output,
            writer,
            stopped,
            Arc::clone(&pid),
        )?;
        Ok(Self {
            inputs,
            replies: Mutex::new(replies),
            stop: Some(stop),
            pid,
            seat,
            deck: baylee_local_link::own_deck(preset, seat),
            record: Vec::new(),
            resume: None,
            outstanding: 1,
            failed: false,
            refusal: false,
        })
    }

    /// The owned child PID for diagnostics; never used to send process signals.
    #[must_use]
    pub fn worker_id(&self) -> Option<u32> {
        let pid = self.pid.load(Ordering::Acquire);
        (pid != 0).then_some(pid)
    }

    fn send(&mut self, input: Input) {
        if self.failed {
            return;
        }
        if self.inputs.try_send(input).is_ok() {
            self.outstanding += 1;
        } else {
            self.failed = true;
            self.refusal = true;
            self.stop.take();
        }
    }
}

impl Drop for ProcessHost {
    fn drop(&mut self) {
        // Cancellation is non-blocking. The supervisor kills and reaps its
        // own Child; dropping the renderer never joins rules work.
        self.stop.take();
    }
}

impl ProcessHost {
    /// Receives the next worker response without blocking.
    pub fn poll(&mut self) -> Vec<HostMessage> {
        if std::mem::take(&mut self.refusal) {
            return vec![HostMessage::Interrupted];
        }
        if self.failed {
            return Vec::new();
        }
        match self
            .replies
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .try_recv()
        {
            Ok(reply) => {
                if self
                    .record
                    .len()
                    .checked_add(reply.record.len())
                    .is_none_or(|size| size > baylee_client_core::bugreport::MAX_INFLATED_BYTES)
                {
                    self.failed = true;
                    self.stop.take();
                    return vec![HostMessage::Interrupted];
                }
                self.record.extend(reply.record);
                if reply.done {
                    self.outstanding = self.outstanding.saturating_sub(1);
                    self.resume = reply.resume;
                }
                if reply
                    .messages
                    .iter()
                    .any(|m| matches!(m, HostMessage::Closed(_) | HostMessage::Interrupted))
                {
                    self.failed = true;
                    self.resume = None;
                }
                reply.messages
            }
            Err(mpsc::error::TryRecvError::Empty) => Vec::new(),
            Err(mpsc::error::TryRecvError::Disconnected) => {
                self.failed = true;
                vec![HostMessage::Interrupted]
            }
        }
    }
    /// Queues a player action.
    pub fn submit(&mut self, action: baylee_engine::choice::PlayerAction) {
        self.send(Input::Action(action));
    }
    /// Queues a seat setting.
    pub fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        self.send(Input::SeatSetting(setting));
    }
    /// The local player's seat.
    #[must_use]
    pub fn seat(&self) -> PlayerId {
        self.seat
    }
    /// Card indices in the local player's opening deck.
    #[must_use]
    pub fn own_deck(&self) -> Vec<CardIndex> {
        self.deck.clone()
    }
    /// Record accepted from this worker.
    #[must_use]
    pub fn record(&self) -> &[u8] {
        &self.record
    }
    /// The last fully acknowledged checkpoint, once all commands have settled.
    #[must_use]
    pub fn resume_point(&self) -> Option<ResumePoint> {
        (!self.failed && self.outstanding == 0)
            .then(|| self.resume.clone())
            .flatten()
    }
    /// Whether a command is still outstanding.
    #[must_use]
    pub fn busy(&self) -> bool {
        !self.failed && self.outstanding != 0
    }
}
