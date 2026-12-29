//! `/manage/…`'s answers, as much of them as the page shows.

use serde::Deserialize;

/// As what somebody administers the gateway.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// One of Baylee Central's administrators, at the official gateway.
    Central,
    /// Somebody the gateway's owner appointed.
    #[default]
    #[serde(other)]
    Gateway,
}

/// How much this gateway's operator lets be ordered from the client.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cap {
    /// Everything there is an order for.
    All,
    /// Nothing.
    Off,
    /// What is about people, cards, tables and announcements, and nothing about
    /// the gateway itself. A gateway from before the cap has no other orders.
    #[default]
    #[serde(other)]
    Play,
}

/// `GET /manage/overview`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Overview {
    /// As what the reader looks.
    pub role: Role,
    /// What may be ordered here.
    #[serde(default)]
    pub orders: Cap,
    /// The gateway's counts.
    pub stats: Stats,
}

/// The gateway's counts.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Stats {
    /// The gateway itself.
    pub gateway: GatewayFacts,
    /// Its accounts.
    pub accounts: Accounts,
    /// Its guests.
    pub guests: Guests,
    /// Who is here.
    pub online: Online,
    /// Its games.
    pub games: Games,
    /// Its engine hosts.
    pub agents: AgentCounts,
}

/// The gateway itself.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct GatewayFacts {
    /// What its operator calls it.
    pub name: Option<String>,
    /// Which build answers. Its fields lie beside the others.
    #[serde(flatten)]
    pub build: Build,
    /// Seconds since it started.
    pub uptime_secs: u64,
}

/// A build.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Build {
    /// The release.
    pub version: String,
    /// Its commit.
    pub commit: String,
}

/// How many of something since three moments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Since {
    /// Since midnight UTC.
    pub today_utc: u64,
    /// In the last seven days.
    pub last_7d: u64,
}

/// The gateway's accounts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Accounts {
    /// All of them.
    pub registered: u64,
    /// The new ones.
    pub created: Since,
}

/// The gateway's guests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Guests {
    /// Those it keeps now.
    pub live: u64,
}

/// Who is here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Online {
    /// Everybody.
    pub players: u64,
    /// In the lobby.
    pub in_lobby: u64,
    /// At a table.
    pub seated: u64,
}

/// The gateway's games.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Games {
    /// Being played.
    pub running: u64,
    /// Rooms that wait.
    pub waiting: u64,
    /// Begun.
    pub started: Since,
    /// Played to an end.
    pub finished_since: Since,
}

/// The gateway's engine hosts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AgentCounts {
    /// Connected.
    pub connected: u64,
    /// The games they have room for.
    pub capacity: Option<u64>,
    /// The games they run.
    pub games: u64,
}

/// `GET /manage/live`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Live {
    /// The gateway's clock when it answered.
    pub at: String,
    /// Who is here.
    pub players: Vec<Player>,
    /// The waiting rooms and the running games.
    pub tables: Vec<Table>,
    /// The engine hosts.
    pub agents: Vec<Agent>,
    /// What the reader may do at each table.
    pub acts: Vec<Acts>,
    /// How many people are here beside `players`.
    pub more_players: usize,
    /// How many tables there are beside `tables`.
    pub more_tables: usize,
}

/// Somebody who is here.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Player {
    /// Their account here.
    pub id: String,
    /// `Name#Tag`.
    pub handle: Option<String>,
    /// Whether they are a guest.
    pub guest: Option<bool>,
    /// Whether they have the lobby open.
    pub in_lobby: bool,
    /// The game they play.
    pub playing: Option<String>,
    /// The room they wait in.
    pub waiting: Option<String>,
    /// The games they watch.
    pub watching: Vec<String>,
    /// Since when they are here.
    pub since: Option<String>,
}

/// A table.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Table {
    /// The game's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// How far it is.
    pub state: Stage,
    /// `Name#Tag` of whoever opened it.
    pub host: Option<String>,
    /// Whether one needs its password.
    pub locked: bool,
    /// Whether it plays an earlier table again.
    pub rematch: bool,
    /// The formats it admits, by Scryfall's keys.
    pub formats: Vec<String>,
    /// What a draft opens, by its English name.
    pub opens: Option<String>,
    /// What kind it is.
    pub kind: Kind,
    /// When it was opened.
    pub created_at: String,
    /// When play began.
    pub started_at: Option<String>,
    /// How many spectators the players are told of.
    pub spectators: u32,
    /// The engine host that runs it.
    pub agent: Option<String>,
    /// Its chairs.
    pub seats: Vec<Seat>,
}

/// How far a table is. The page lists the later ones first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// It is being played.
    Playing,
    /// A draft that has begun.
    Drafting,
    /// It waits for players, or is something this client does not know.
    #[default]
    #[serde(other)]
    Waiting,
}

/// What kind of table it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A ranked duel.
    Ranked,
    /// An encounter of the Adventure.
    Adventure,
    /// A Daily or Weekly challenge.
    Challenge,
    /// A Tower run.
    Tower,
    /// A table of the evaluation lab.
    Lab,
    /// A draft.
    Draft,
    /// A room of the lobby.
    #[default]
    #[serde(other)]
    Room,
}

/// A chair.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Seat {
    /// `human` or `ai`.
    pub kind: String,
    /// The house AI's difficulty.
    pub ai: Option<String>,
    /// Whose account sits there.
    pub account_id: Option<String>,
    /// `Name#Tag` of whoever sits there.
    pub player: Option<String>,
    /// What plays it, where a bridge does.
    pub bridge: Option<String>,
    /// The model ordered for it, which may not have come yet.
    pub hosted: Option<Hosted>,
    /// The format of the deck brought to it.
    pub format: Option<String>,
}

impl Seat {
    /// Whether nobody has it.
    #[must_use]
    pub fn free(&self) -> bool {
        self.kind != "ai"
            && self.account_id.is_none()
            && self.player.is_none()
            && self.bridge.is_none()
            && self.hosted.is_none()
    }
}

/// A model the gateway seats.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Hosted {
    /// What it is called.
    pub label: String,
}

/// An engine host.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Agent {
    /// Its name.
    pub name: String,
    /// Whether it is the gateway's own machine.
    pub local: bool,
    /// The games it has room for.
    pub capacity: u32,
    /// The games it runs.
    pub games: u32,
    /// Its machine's cores.
    pub cores: Option<u32>,
    /// The share of them that is busy.
    pub cpu: Option<f64>,
    /// Its machine's memory.
    pub mem_total: Option<u64>,
    /// Of it in use.
    pub mem_used: Option<u64>,
}

/// What the reader may do at a table: what is `None` may be done.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Acts {
    /// The game's id.
    pub id: String,
    /// Why it cannot be followed unseen.
    pub watch: Option<Barred>,
    /// Why it cannot be ended.
    pub close: Option<Barred>,
}

/// Why something cannot be done at a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Barred {
    /// The gateway lets nobody do it.
    SwitchedOff,
    /// It is not being played.
    NotPlaying,
    /// Its engine has not come yet.
    Starting,
    /// It started before the update that allows it.
    BeforeUpdate,
    /// The reader sits at it.
    Seated,
    /// Two hosts run it.
    TwoHosts,
    /// Its kind has rules of its own; also a reason of a newer gateway's.
    #[serde(other)]
    OwnRules,
}

/// `GET /manage/metrics`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Metrics {
    /// How many samples make the hour.
    pub keep: usize,
    /// The gateway's cores.
    pub cores: u32,
    /// The machine.
    pub host: Host,
    /// The newest sample.
    pub now: Option<Sample>,
    /// The samples asked for.
    pub history: Samples,
    /// The columns of the game asked for.
    pub games: Vec<GameSamples>,
}

/// The machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Host {
    /// Its memory.
    pub mem_total: Option<u64>,
    /// Its disk.
    pub disk_total: Option<u64>,
    /// The database's size.
    pub db_size: Option<u64>,
}

/// The newest sample.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Sample {
    /// The share of all cores that is busy.
    pub cpu: Option<f64>,
    /// Memory in use.
    pub mem_used: Option<u64>,
    /// Disk in use.
    pub disk_used: Option<u64>,
    /// Bytes a second received.
    pub net_in: Option<f64>,
    /// Bytes a second sent.
    pub net_out: Option<f64>,
    /// Open sockets.
    pub sockets: Option<u32>,
    /// Requests a second.
    pub requests: f64,
    /// Cores the gateway itself uses.
    pub gateway_cpu: Option<f64>,
    /// Memory the gateway itself uses.
    pub gateway_rss: Option<u64>,
    /// The database's answer time.
    pub db_ms: Option<f64>,
    /// Database connections in use.
    pub db_busy: Option<u32>,
    /// Game frames a second.
    pub frames: f64,
    /// The games' mean answer time.
    pub answer_ms: Option<f64>,
    /// What each game uses.
    pub games: Vec<GameSample>,
    /// What passes through each game.
    pub relay: Vec<GameTraffic>,
}

/// What a game uses.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct GameSample {
    /// Which.
    pub game_id: String,
    /// Cores.
    pub cpu: Option<f64>,
    /// Memory.
    pub rss: u64,
}

/// What passes through a game.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct GameTraffic {
    /// Which.
    pub game_id: String,
    /// Its answer time.
    pub answer_ms: Option<f64>,
}

/// Samples, a column per measurement.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Samples {
    /// When each was taken.
    pub at: Vec<u64>,
    /// The machine's processor.
    pub cpu: Vec<Option<f64>>,
    /// The machine's memory.
    pub mem_used: Vec<Option<f64>>,
    /// The gateway's processor.
    pub gateway_cpu: Vec<Option<f64>>,
    /// The gateway's memory.
    pub gateway_rss: Vec<Option<f64>>,
    /// The database's answer time.
    pub db_ms: Vec<Option<f64>>,
    /// The games' answer time.
    pub answer_ms: Vec<Option<f64>>,
}

/// One game's samples.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct GameSamples {
    /// Which.
    pub game_id: String,
    /// Its cores.
    pub cpu: Vec<Option<f64>>,
    /// Its memory.
    pub rss: Vec<Option<f64>>,
}
