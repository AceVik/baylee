//! Private desktop IPC. Presets and tapes retain their JSON representation.
use crate::{HostMessage, ResumePoint};
use baylee_core::{ids::PlayerId, preset::LoopPolicy};
use baylee_protocol::execution::{Identity, Variant};
use serde::{Deserialize, Serialize};

/// Version of the private desktop pipe format.
pub const SCHEMA: u32 = 3;
/// A kept tape can be 256 MiB. Ordinary messages have a smaller independent cap.
pub const INITIAL_LIMIT: usize = baylee_core::wire::MAX_LOCAL_RECORD_BYTES + 1024 * 1024;
/// Maximum bytes exchanged before the owner trusts its worker.
pub const HELLO_LIMIT: usize = 16 * 1024;
/// Maximum ordinary request or response in bytes.
pub const FRAME_LIMIT: usize = 16 * 1024 * 1024;
/// Maximum record bytes sent per progress frame.
pub const RECORD_CHUNK: usize = 1024 * 1024;

/// Exact protocol and rules identity for the selected local mode.
#[derive(Serialize, Deserialize)]
pub struct Contract {
    /// Local wire version.
    pub schema: u32,
    /// Seat view version.
    pub view: u32,
    /// Selected engine identity.
    pub execution: Identity,
}

impl Contract {
    /// Contract of the current build for a policy.
    #[must_use]
    pub fn new(policy: LoopPolicy) -> Self {
        let variant = match policy {
            LoopPolicy::Off => Variant::Standard,
            LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => Variant::StandardLoops,
        };
        let (build, revision) = baylee_build::engine();
        Self {
            schema: SCHEMA,
            view: baylee_view::VIEW_VERSION,
            execution: Identity::native(
                variant,
                build,
                revision,
                u32::from(baylee_core::preset::AIProfile::GENERATION),
            ),
        }
    }

    /// Answers a hello only for the two supported desktop variants.
    #[must_use]
    pub fn matching(&self) -> Option<Self> {
        let policy = match self.execution.variant {
            Variant::Standard => LoopPolicy::Off,
            Variant::StandardLoops => LoopPolicy::CompRulesDraw,
            Variant::Tower => return None,
        };
        self.accepts(policy).then(|| Self::new(policy))
    }

    /// Whether both ends selected the same protocol and execution identity.
    #[must_use]
    pub fn accepts(&self, policy: LoopPolicy) -> bool {
        let ours = Self::new(policy);
        self.schema == ours.schema && self.view == ours.view && self.execution == ours.execution
    }
}

/// Operation to perform after the two executables agree.
#[derive(Serialize, Deserialize)]
pub enum Initial {
    /// Start from a preset encoded as JSON.
    New {
        /// Preset encoded as JSON.
        preset: Vec<u8>,
        /// Name chosen by the owner for the kept record.
        name: String,
    },
    /// Resume the kept game after checking its hash.
    Resume {
        /// Recorded JSON Lines.
        record: Vec<u8>,
        /// Name of the kept game.
        name: String,
        /// Last accepted state hash.
        hash: String,
    },
    /// Project an existing local record.
    Replay {
        /// Recorded JSON Lines.
        record: Vec<u8>,
        /// Requested replay header.
        header: Vec<u8>,
        /// Continue with annotations after a mismatch.
        verify_note: bool,
    },
}

/// Initial state for one game or replay.
#[derive(Serialize, Deserialize)]
pub struct Bootstrap {
    /// Offline external chairs, empty for an ordinary game or replay.
    pub external: Vec<crate::external::ExternalSeat>,
    /// Opening operation.
    pub initial: Initial,
    /// Seat the client owns.
    pub seat: PlayerId,
    /// Display names in seat order.
    pub names: Vec<String>,
}

impl Bootstrap {
    /// Reads the requested game preset.
    ///
    /// # Errors
    /// The supplied preset or record header is invalid.
    pub fn preset(&self) -> Result<baylee_core::preset::GamePreset, String> {
        match &self.initial {
            Initial::New { preset: json, .. } => {
                let preset: baylee_core::preset::GamePreset =
                    serde_json::from_slice(json).map_err(|_| "the local game setup is invalid")?;
                baylee_core::preset::GameType::check_hosted(preset.house_rules.game_type.as_ref())?;
                Ok(preset)
            }
            Initial::Resume { record, .. } | Initial::Replay { record, .. } => {
                recorded_preset(record)
            }
        }
    }
}

/// Reads the bounded first line to select the engine mode. The engine validates the full record.
///
/// # Errors
/// The header is invalid or requires another variant.
pub fn recorded_preset(record: &[u8]) -> Result<baylee_core::preset::GamePreset, String> {
    let first = record
        .split(|byte| *byte == b'\n')
        .next()
        .ok_or("the record has no header")?;
    // The same independent header bound as the hosted replay selection path.
    if first.len() > 2 * 1024 * 1024 {
        return Err("the local record header is too large".into());
    }
    let baylee_record::Line::Header {
        preset, execution, ..
    } = serde_json::from_slice(first).map_err(|_| "the local record header is invalid")?
    else {
        return Err("the record has no header".into());
    };
    baylee_core::preset::GameType::check_hosted(preset.house_rules.game_type.as_ref())?;
    let expected = Contract::new(preset.house_rules.loop_policy)
        .execution
        .variant;
    if execution.is_some_and(|identity| identity.variant != expected) {
        return Err("the record requires a different local engine variant".into());
    }
    Ok(*preset)
}

#[test]
fn a_special_game_type_never_selects_an_ordinary_local_engine() {
    use baylee_core::preset::{
        FormatId, GamePreset, HouseRules, SeatCapabilities, SeatController, SeatSpec,
        SpecialGameType,
    };
    let chair = SeatSpec {
        controller: SeatController::Open,
        capabilities: SeatCapabilities::default(),
        deck: vec![],
        sideboard: vec![],
        commanders: vec![],
        starting_life: None,
        starting_hand: None,
        starting_battlefield: vec![],
        emblems: vec![],
        team: None,
    };
    let preset = GamePreset {
        seed: 1,
        format: FormatId::Freeform,
        house_rules: HouseRules {
            game_type: Some(SpecialGameType::Star),
            ..HouseRules::new_table()
        },
        seats: vec![chair; 5],
        prints: vec![],
        modifiers: vec![],
        rules: baylee_core::card_metadata::RulesMetadata::default(),
    };
    preset.validate().unwrap();
    let open = Bootstrap {
        initial: Initial::New {
            preset: serde_json::to_vec(&preset).unwrap(),
            name: String::new(),
        },
        seat: PlayerId::new(0),
        names: vec![],
        external: vec![],
    };
    let header = baylee_record::Line::Header {
        record: baylee_record::RECORD_VERSION,
        build: String::new(),
        preset: Box::new(preset),
        hash: String::new(),
        seen: None,
        execution: None,
    };
    let record = serde_json::to_vec(&header).unwrap();
    let current = open.preset().unwrap();
    assert_eq!(current.house_rules.game_type, Some(SpecialGameType::Star));
    assert_eq!(recorded_preset(&record).unwrap(), current);
    let mut old = Contract::new(current.house_rules.loop_policy);
    old.view = 119;
    assert!(old.matching().is_none());
}

/// One command for the owned engine.
#[derive(Serialize, Deserialize)]
pub enum Input {
    /// Play a seat action.
    Action(baylee_engine::choice::PlayerAction),
    /// Change a seat setting.
    SeatSetting(baylee_view::SeatSetting),
    /// Apply a decision only to the matching live binding and open offer.
    ExternalAction {
        /// Submitting binding.
        binding: crate::external::ExternalSeat,
        /// Per-seat engine decision anchor.
        decision: u64,
        /// Monotonic internal request number for idempotent retry.
        request: u64,
        /// Engine answer.
        action: baylee_engine::choice::PlayerAction,
    },
    /// Ratchet a seat's controller generation and republish its state.
    ReplaceExternal {
        /// Binding being replaced.
        binding: crate::external::ExternalSeat,
        /// New, strictly higher generation.
        next_generation: u64,
    },
}

/// One message from the owned engine.
#[derive(Serialize, Deserialize)]
pub enum Output {
    /// Identity is checked before the first view or record enters the renderer.
    Hello(Contract),
    /// A slice of play or recorded bytes.
    Progress(Reply),
    /// A replay tape segment and its completion state.
    Projection {
        /// Encoded tape lines.
        lines: Vec<u8>,
        /// Progress from zero to one hundred.
        percent: u8,
        /// The operation has settled.
        done: bool,
    },
}

/// One slice of game output.
#[derive(Serialize, Deserialize)]
pub struct Reply {
    /// External updates from this slice. Large updates travel in separate frames.
    pub external: Vec<crate::external::ExternalEvent>,
    /// Events for the renderer.
    pub messages: Vec<HostMessage>,
    /// Recorded JSON Lines.
    pub record: Vec<u8>,
    /// Checkpoint for a settled game.
    pub resume: Option<ResumePoint>,
    /// The operation has settled.
    pub done: bool,
}
