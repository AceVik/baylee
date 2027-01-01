//! What Baylee Central answers an administrator of its own who asks from the
//! game client (Central's `central:docs/administration.md` §"From the game
//! client (25 December 2026)").
//!
//! The page asks with [`central_api::admin::client::Ask`] through
//! `central_client::Session::administration`, changes something with
//! [`central_api::admin::client::Change`] through `administer`, and reads the
//! answer here ([`Answer::read`]). An account that is no administrator of
//! Central's is answered `Rejected`, and so is every question by a Central from
//! before them: the page has nothing to show then, and nobody is signed out.
//! `administer` answers `false` where Central wants the password first: the
//! sign-in is more than 30 minutes old, nothing was done, and signing in anew
//! is what helps.
//!
//! Moments are Unix seconds, days are counted from 1970-01-01, and an id is its
//! sixteen bytes. The answers are read leniently, as the gateway's are.

use central_api::ranked::Rank;
use serde::Deserialize;
use serde_json::Value;

pub mod calendar;
pub mod sums;

/// What has an id at Central.
pub type Id = [u8; 16];

/// `id` as people write it.
#[must_use]
pub fn written(id: Id) -> String {
    uuid::Uuid::from_bytes(id).to_string()
}

/// `Name#Tag` as the gateways write it; none for an account without a name.
#[must_use]
pub fn handle(name: Option<&str>, tag: Option<u32>) -> Option<String> {
    Some(match (name?, tag) {
        (name, Some(tag)) => format!("{name}#{}", central_api::profile::tag_text(tag)),
        (name, None) => name.to_owned(),
    })
}

/// An answer of Central's.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(tag = "answer", rename_all = "snake_case")]
pub enum Answer {
    /// Its accounts and gateways, in counts.
    Overview {
        /// The counts.
        overview: Overview,
    },
    /// Its statistics.
    Statistics {
        /// All of them.
        statistics: Box<Statistics>,
    },
    /// Where people registered and signed in from. Show
    /// [`central_api::admin::countries::ATTRIBUTION`] beside them, the words and
    /// the link: the lookup's licence asks for it.
    Countries {
        /// The counts.
        counts: Vec<CountryCount>,
    },
    /// The ladder.
    Ladder {
        /// Its sums.
        ladder: Box<sums::Ladder>,
    },
    /// The AI players' finished ranked games.
    AiResults {
        /// Those that played most first.
        players: Vec<sums::AiResult>,
    },
    /// The Daily and Weekly tasks and the Tower.
    Challenges {
        /// Their sums.
        challenges: Box<sums::Challenges>,
    },
    /// Whether the chat works.
    ChatHealth {
        /// Its sums.
        chat: sums::ChatHealth,
    },
    /// Ranked games, all or one account's.
    Games {
        /// The newest first.
        games: Vec<Game>,
        /// What the next page begins after; none on the last one. A page may
        /// be short, or empty, and still have a next.
        next: Option<Id>,
    },
    /// Who sits in the ranked games asked about.
    Seated {
        /// Those Central knows.
        games: Vec<Seated>,
        /// Whether Central's operator lets no administrator see it.
        #[serde(default)]
        switched_off: bool,
    },
    /// Accounts.
    Accounts {
        /// The newest first.
        accounts: Vec<Account>,
        /// Whether there are more, after the last one's id.
        more: bool,
    },
    /// One account.
    Account {
        /// The account.
        account: Account,
        /// The gateways it registered.
        gateways: Vec<OwnedGateway>,
        /// Whether it is kept out of ranked matches.
        #[serde(default, rename = "bar")]
        barred: Barred,
    },
    /// The AI players.
    AiPlayers {
        /// The oldest first.
        players: Vec<AiPlayer>,
        /// The most games a day one may be allowed; none for a Central that does
        /// not change it from here yet.
        #[serde(default)]
        most_daily_games: Option<u32>,
    },
    /// The settings for all of them.
    AiSettings {
        /// The settings.
        settings: AiSettings,
        /// When they last changed.
        changed_at: Option<i64>,
    },
    /// The ladder's seasons and the tasks' calendar.
    Seasons {
        /// Both.
        calendar: calendar::Calendar,
    },
    /// Bug reports.
    Reports {
        /// In the order asked for.
        reports: Vec<Report>,
        /// How many the filter finds.
        total: u64,
    },
    /// One bug report.
    Report {
        /// The report.
        report: Box<ReportPage>,
    },
    /// Registered gateways.
    Gateways {
        /// The newest first.
        gateways: Vec<Gateway>,
        /// Whether there are more, after the last one's id.
        more: bool,
    },
    /// The audit trail.
    Audit {
        /// The newest first.
        events: Vec<Event>,
        /// Whether there are more, after the last one's id.
        more: bool,
    },
    /// Something this client does not know.
    #[default]
    #[serde(other)]
    Unknown,
}

impl Answer {
    /// Reads what `Session::administration` gave.
    ///
    /// # Errors
    /// Where the answer has not the shape this client knows.
    pub fn read(answer: Value) -> Result<Self, serde_json::Error> {
        serde_json::from_value(answer)
    }
}

/// Central's accounts and gateways, in counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Overview {
    /// Accounts.
    pub accounts: u64,
    /// Made in the last seven days.
    pub accounts_week: u64,
    /// That moved here from the first gateway.
    pub moved: u64,
    /// Gateways that wait for approval.
    pub gateways_pending: u64,
    /// Approved ones.
    pub gateways_approved: u64,
    /// Disabled ones.
    pub gateways_disabled: u64,
    /// Heard of in the last 90 seconds.
    pub gateways_online: u64,
}

/// Central's statistics for a period. Its days are UTC days, a week begins on
/// its Monday, and a day without anything is left out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Statistics {
    /// The first day counted; today is the last.
    pub first_day: i64,
    /// How many accounts there are now.
    pub accounts: Accounts,
    /// People's accounts made each day.
    pub new_accounts: Vec<DayCount>,
    /// The ranked matches of each day, by format.
    pub games: Vec<GameDay>,
    /// How people's games against an AI player ended for them.
    pub people_against_ai: Outcomes,
    /// The running season's players by format and league.
    pub leagues: Vec<LeagueCount>,
    /// The hosts with the most games, at most twenty.
    pub hosts: Vec<HostCount>,
    /// How long the games took, by format.
    pub durations: Vec<Durations>,
    /// People who signed in, each day.
    pub activity: Vec<ActivityDay>,
    /// Of the accounts made in a week, how many signed in during another.
    pub retention: Vec<RetentionCell>,
    /// How many accounts each of those weeks made: what a cell of
    /// [`Self::retention`] is a share of.
    pub cohorts: Vec<DayCount>,
}

/// How many accounts there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Accounts {
    /// People's.
    pub people: u64,
    /// AI players'.
    pub ai: u64,
}

/// A count on one day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct DayCount {
    /// The day.
    pub day: i64,
    /// How many.
    pub count: u64,
}

/// One day's ranked matches in one format.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct GameDay {
    /// The day they were made.
    pub day: i64,
    /// `standard`, `highlander` or `commander`.
    pub format: String,
    /// With a result.
    pub finished: u64,
    /// Without one.
    pub void: u64,
    /// Of the finished, a person's search an AI player filled.
    pub fill_in: u64,
    /// Of the finished, two AI players.
    pub carousel: u64,
}

/// How games ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Outcomes {
    /// Won.
    pub wins: u64,
    /// Lost.
    pub losses: u64,
    /// Drawn.
    pub draws: u64,
}

/// How many players of a format stand in a league.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct LeagueCount {
    /// The format.
    pub format: String,
    /// The league, `unranked` or `paper` to `champion`.
    pub league: String,
    /// People.
    pub people: u64,
    /// AI players.
    pub ai: u64,
}

/// The finished games of one host.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct HostCount {
    /// Its origin.
    pub origin: String,
    /// Its games.
    pub games: u64,
}

/// How long a format's games took.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Durations {
    /// The format.
    pub format: String,
    /// Its games.
    pub games: u64,
    /// The median, in seconds.
    pub median: u32,
    /// Nine of ten took at most this long.
    pub p90: u32,
}

/// The people who signed in with their password, as counted on one day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ActivityDay {
    /// The day.
    pub day: i64,
    /// In the 24 hours before it.
    pub daily: u64,
    /// In the seven days before it.
    pub weekly: u64,
}

/// Of the accounts made in one week, those that signed in during another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct RetentionCell {
    /// The Monday of the week they were made.
    pub cohort: i64,
    /// The Monday of the week they signed in.
    pub week: i64,
    /// How many.
    pub accounts: u64,
}

/// Where from, in one month.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct CountryCount {
    /// The month's first day.
    pub month: i64,
    /// The country's two letters, `ZZ` where nobody knows.
    pub country: String,
    /// `registration` or `sign_in`.
    pub event: String,
    /// How many; none for fewer than five, which is all that is told then.
    pub count: Option<u32>,
}

/// One finished ranked game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Game {
    /// Its id.
    pub id: Id,
    /// Its format.
    pub format: String,
    /// When its result came.
    pub finished_at: i64,
    /// About how long it took.
    pub seconds: u32,
    /// The hosting gateway's origin.
    pub origin: String,
    /// How a match with an AI player was made, `fill_in` or `carousel`; none
    /// for two people.
    pub arranged: Option<String>,
    /// The two players.
    pub players: Vec<GamePlayer>,
}

/// One player of a ranked game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct GamePlayer {
    /// Their account.
    pub account: Id,
    /// Their display name.
    pub display_name: Option<String>,
    /// Their tag.
    pub tag: Option<u32>,
    /// What an AI player is; none for a person.
    pub ai: Option<AiBadge>,
    /// How it ended for them.
    pub result: GameResult,
    /// What their rating moved by.
    pub delta: Option<i32>,
}

/// A ranked game that runs or is over, by its id at its host.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Seated {
    /// Its id at its host.
    pub game: Id,
    /// Its id at Central.
    pub id: Id,
    /// Its format.
    pub format: String,
    /// The two players, in the order of their chairs.
    pub players: Vec<SeatedPlayer>,
}

/// Who sits in a chair of a ranked game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SeatedPlayer {
    /// Their account.
    pub account: Id,
    /// Their display name.
    pub display_name: Option<String>,
    /// Their tag.
    pub tag: Option<u32>,
    /// What an AI player is; none for a person.
    pub ai: Option<AiBadge>,
    /// Their rating as the game began.
    pub rating: Option<Rated>,
    /// Their deck, while the game runs.
    pub deck: Option<SeatedDeck>,
}

/// A rating.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Rated {
    /// In Elo points.
    pub elo: i32,
    /// Its rank; none where a newer Central has one this client does not know.
    #[serde(deserialize_with = "known")]
    pub rank: Option<Rank>,
}

/// A deck a ranked game is played with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SeatedDeck {
    /// What its player calls it.
    pub title: Option<String>,
    /// Its own rating.
    pub rating: Option<Rated>,
}

/// What this client knows of a value, and nothing for one it does not.
fn known<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned>(
    value: D,
) -> Result<Option<T>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(value)?).ok())
}

/// How a ranked game ended for one of its players.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameResult {
    /// They won.
    Win,
    /// They lost.
    Loss,
    /// Neither won; also a word of a newer Central's.
    #[default]
    #[serde(other)]
    Draw,
}

/// What an AI player is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiBadge {
    /// `house`, `model` or `net`.
    pub kind: String,
    /// The mind as players read it.
    pub label: String,
}

/// One account.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Account {
    /// Its id.
    pub id: Id,
    /// Its display name.
    pub display_name: Option<String>,
    /// Its tag.
    pub tag: Option<u32>,
    /// `registered` here, or `legacy`: moved from the first gateway.
    pub source: String,
    /// `pending`, `enrolled` or `restored`: how far its registration is.
    pub state: String,
    /// Since when.
    pub created_at: i64,
    /// Its last sign-in.
    pub last_sign_in_at: Option<i64>,
    /// Until when it is kept out of ranked matches.
    pub barred_until: Option<i64>,
}

/// What keeps an account out of ranked matches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Bar {
    /// Since when.
    pub since: i64,
    /// Until when.
    pub until: i64,
    /// Why, as the player reads it.
    pub reason: String,
}

/// Whether an account is kept out of ranked matches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "Option<Bar>")]
pub enum Barred {
    /// Central does not say: it signs nobody out and keeps nobody out yet.
    #[default]
    Unsaid,
    /// It is not.
    No,
    /// It is.
    Held(Bar),
}

impl From<Option<Bar>> for Barred {
    fn from(bar: Option<Bar>) -> Self {
        bar.map_or(Self::No, Self::Held)
    }
}

/// A gateway an account registered.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct OwnedGateway {
    /// Its id.
    pub id: Id,
    /// Its origin.
    pub origin: String,
    /// Whether it is approved.
    pub approved: bool,
}

/// One AI player.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiPlayer {
    /// Its account.
    pub account: Id,
    /// Its name.
    pub display_name: Option<String>,
    /// Its tag.
    pub tag: Option<u32>,
    /// `house`, `model` or `net`.
    pub kind: String,
    /// The mind's key, `house:expert`.
    pub profile: String,
    /// Instructions, only where the answer includes them.
    pub prompt: Option<String>,
    /// The mind as players read it.
    pub label: String,
    /// Whether it is switched on.
    pub enabled: bool,
    /// The games it may play at once.
    pub max_games: u8,
    /// And in a day; none for no limit.
    pub daily_games: Option<u32>,
    /// The matches it plays now.
    pub live_matches: u32,
    /// Those begun today.
    pub games_today: u32,
    /// Its ratings.
    pub ratings: Vec<AiRating>,
    /// The program that plays it.
    pub runner: Runner,
}

/// An AI player's rating in one format.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiRating {
    /// The format.
    pub format: String,
    /// The rating.
    pub elo: i32,
    /// Its games.
    pub games: u32,
    /// Won.
    pub wins: u32,
    /// Lost.
    pub losses: u32,
    /// Drawn.
    pub draws: u32,
}

/// The program that plays an AI player.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Runner {
    /// The formats it offers to play now. None while it plays as much as it may,
    /// is switched off, or is not there.
    pub offers: Vec<String>,
    /// When it last signed in.
    pub last_sign_in: Option<i64>,
    /// When it last read how it is set up.
    pub read_at: Option<i64>,
    /// Whether it knows the last change of that.
    pub setup: SetupRead,
    /// Why it offers nothing, as it last said: `wrong_mind`, `mind_not_ready`,
    /// `no_facts`, `no_deck`, `stopping` or `other`.
    pub problem: Option<String>,
}

/// Whether a runner knows how its AI player is set up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupRead {
    /// It read the last change.
    Current,
    /// It read one before it.
    Behind,
    /// It never read any.
    #[default]
    #[serde(other)]
    Never,
}

/// The settings for all AI players. To change them, fill a
/// [`central_api::admin::AiSettings`], which knows their bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    /// Whether an AI player may fill a person's search.
    pub fill_in: bool,
    /// After how many seconds.
    pub fill_in_after: u16,
    /// Minutes an AI player's session must have left to begin a game.
    pub drain_minutes: u16,
    /// Seats for AI players at once.
    pub global_seats: u8,
    /// Games each host keeps free for people.
    pub host_reserve: u8,
    /// Matches between two AI players at once.
    pub carousel_games: u8,
    /// And in a day.
    pub carousel_daily: u32,
}

impl From<AiSettings> for central_api::admin::AiSettings {
    fn from(read: AiSettings) -> Self {
        Self {
            fill_in: read.fill_in,
            fill_in_after: read.fill_in_after,
            drain_minutes: read.drain_minutes,
            global_seats: read.global_seats,
            host_reserve: read.host_reserve,
            carousel_games: read.carousel_games,
            carousel_daily: read.carousel_daily,
        }
    }
}

/// How far a bug report is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportState {
    /// Nobody looked at it.
    New,
    /// Somebody did.
    Triaged,
    /// Somebody works on it.
    InProgress,
    /// Done.
    Resolved,
    /// It stays as it is.
    WontFix,
    /// Another report says the same.
    Duplicate,
    /// A word of a newer Central's.
    #[default]
    #[serde(other)]
    Unknown,
}

impl ReportState {
    /// The word Central takes for it in
    /// [`central_api::admin::client::Change::SetReportStatus`].
    #[must_use]
    pub const fn status(self) -> Option<central_api::reports::ReportStatus> {
        use central_api::reports::ReportStatus as Status;
        Some(match self {
            Self::New => Status::New,
            Self::Triaged => Status::Triaged,
            Self::InProgress => Status::InProgress,
            Self::Resolved => Status::Resolved,
            Self::WontFix => Status::WontFix,
            Self::Duplicate => Status::Duplicate,
            Self::Unknown => return None,
        })
    }
}

/// One bug report in a list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Report {
    /// Its id.
    pub id: Id,
    /// When it came.
    pub created_at: i64,
    /// When it last changed.
    pub updated_at: i64,
    /// The gateway it came through.
    pub gateway: String,
    /// That gateway's version.
    pub gateway_version: Option<String>,
    /// `gateway`, `direct` or `token`.
    pub channel: String,
    /// `bug`, `improvement`, `feedback`, `crash` or `other`.
    pub kind: String,
    /// How far it is.
    pub status: ReportState,
    /// Its first words. A player's text: shown as it is, never followed.
    pub excerpt: String,
    /// The client's version.
    pub build: Option<String>,
    /// The first words of a crash.
    pub crash: Option<String>,
    /// Whether a game's record is with it.
    pub has_record: bool,
    /// `critical`, `high`, `normal` or `low`.
    pub priority: Option<String>,
    /// Its labels.
    pub labels: Vec<String>,
    /// The issue it became.
    pub issue: Option<u32>,
    /// Counts its changes: a change names the number it was made from, and
    /// Central answers `Conflict` where somebody was faster.
    pub revision: u32,
    /// How many notes it has.
    pub notes: u32,
}

/// One bug report whole.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ReportPage {
    /// What the list says.
    pub report: Report,
    /// The author's own text. It cannot issue a command or fetch an image.
    pub text: String,
    /// The game it is about.
    pub game: Option<String>,
    /// The client's commit.
    pub commit: Option<String>,
    /// Where it crashed.
    pub crash_location: Option<String>,
    /// The notes, the oldest first.
    pub notes: Vec<Note>,
}

/// A note at a bug report.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Note {
    /// When.
    pub at: i64,
    /// Whether the reader wrote it.
    pub own: bool,
    /// Whether a program did.
    pub by_token: bool,
    /// The text.
    pub text: String,
}

/// Whether a gateway may be used with Central's accounts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Approval {
    /// It may.
    Approved,
    /// Not any more.
    Disabled,
    /// Nobody decided yet; also a word of a newer Central's.
    #[default]
    #[serde(other)]
    Pending,
}

/// One registered gateway.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Gateway {
    /// Its id.
    pub id: Id,
    /// Its origin.
    pub origin: String,
    /// Its name.
    pub name: String,
    /// The version it said it runs.
    pub version: String,
    /// Whether it is this project's own.
    pub official: bool,
    /// The display name of who registered it.
    pub owner_name: Option<String>,
    /// And their tag.
    pub owner_tag: Option<u32>,
    /// Whether it is approved.
    pub state: Approval,
    /// Whether it may host ranked matches.
    pub ranked: bool,
    /// Ranked matches it hosts now; none for a Central that does not take ranked
    /// hosting away from here yet.
    pub matches: Option<u32>,
    /// Those of them that nobody else could take over.
    pub matches_alone: u32,
    /// Whether it was heard of in the last 90 seconds.
    pub online: bool,
    /// When it was last heard of.
    pub last_seen: Option<i64>,
    /// Since when it is registered.
    pub created_at: i64,
}

/// One line of the audit trail.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Event {
    /// Its id.
    pub id: Id,
    /// When.
    pub at: i64,
    /// What was done, by its key: `ai.enabled`.
    pub action: String,
    /// Who did it; none for the operator, a program, and an account that is
    /// gone.
    pub actor: Option<Who>,
    /// The account it concerns.
    pub account: Option<Who>,
    /// The name of the gateway it concerns.
    pub gateway: Option<String>,
}

/// An account in a line of the audit trail.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Who {
    /// Its id.
    pub id: Id,
    /// Its display name.
    pub display_name: Option<String>,
    /// Its tag.
    pub tag: Option<u32>,
}
