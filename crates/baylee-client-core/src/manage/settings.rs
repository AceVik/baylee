//! `GET /manage/settings`: what is set at the gateway and may be set from here,
//! its maintenance, and whether what only its operator sets is set.

use serde::Deserialize;

/// The answer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Current player admission mode.
    pub sign_in: String,
    /// Whether the operator alone sets the mode.
    pub sign_in_locked: bool,
    /// The gateway's clock when it answered.
    pub at: String,
    /// The maintenance, and what one would do now.
    pub maintenance: Maintenance,
    /// The limits, in the order they are shown in.
    pub limits: Vec<Limit>,
    /// What is on or off.
    pub switches: Vec<Switch>,
    /// Tidying up the database.
    pub upkeep: Upkeep,
    /// How much its log says.
    pub log: Log,
    /// The language models the seat agents here offer.
    pub models: Vec<Model>,
    /// What only the operator sets.
    pub operators: Vec<Operators>,
}

/// How it stands with a maintenance.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Maintenance {
    /// The one that is planned or under way.
    pub planned: Option<Planned>,
    /// How many games one could end now.
    pub ends: u64,
    /// How many it leaves whatever is ordered.
    pub stays: u64,
}

/// A maintenance that is planned or under way.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Planned {
    /// Stable plan id, absent at older gateways.
    pub plan: String,
    /// From when on no new game starts.
    pub begins: String,
    /// When it is over by itself.
    pub ends: String,
    /// Whether the games that count for nothing are ended then.
    pub end_games: bool,
}

/// A limit.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Limit {
    /// Which: the gateway's own word.
    pub key: String,
    /// What it is; none for no bound.
    pub value: Option<u64>,
    /// What it is where nobody set it.
    pub usual: u32,
    /// The least it may be.
    pub least: u32,
    /// The most it may be.
    pub most: u32,
    /// The operator set it.
    pub locked: bool,
    /// Since when an administrator has it so.
    pub since: Option<String>,
    /// Who, where the gateway can name them.
    pub by: Option<String>,
    /// How many there are now, for those of the whole gateway.
    pub now: Option<u64>,
}

/// Something that is on or off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Switch {
    /// Which: the gateway's own word.
    pub key: String,
    /// Whether it is on.
    pub on: bool,
    /// The operator set it.
    pub locked: bool,
    /// As a limit's.
    pub since: Option<String>,
    /// As a limit's.
    pub by: Option<String>,
}

/// Tidying up the database.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Upkeep {
    /// The task that runs now.
    pub running: Option<Running>,
    /// What can be ordered.
    pub tasks: Vec<Task>,
}

/// The task that runs now.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Running {
    /// Which.
    pub task: String,
    /// Since when.
    pub since: String,
}

/// A task and how it last ended.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Task {
    /// Which: the gateway's own word.
    pub key: String,
    /// Whether it can be done.
    pub possible: bool,
    /// When it last ended.
    pub last: Option<String>,
    /// How long it took then, in milliseconds.
    pub took_ms: Option<u64>,
    /// Whether it was done then.
    pub done: Option<bool>,
}

/// How much the gateway's log says.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Log {
    /// What can say more: the gateway's own words.
    pub parts: Vec<String>,
    /// What says more now.
    pub raised: Option<Raised>,
}

/// The part of the log that says more now.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Raised {
    /// Which.
    pub part: String,
    /// Until when.
    pub until: String,
}

/// A language model at a seat agent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Model {
    /// The seat agent.
    pub host: String,
    /// The profile's id there.
    pub profile: String,
    /// What players see it called.
    pub name: String,
    /// How the agent says it stands: its own word.
    pub state: String,
    /// Whether it may be seated.
    pub enabled: bool,
    /// Games it plays now.
    pub games: u32,
}

/// Something only the operator sets.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Operators {
    /// The variable.
    pub name: String,
    /// Whether it is set. What it is set to is told to nobody.
    pub set: bool,
}
