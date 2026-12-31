//! Play and its Create-table sheet (the shell design, `DESIGN-v5.md` §4,
//! §5), decided without a window: the gateway's clocks and their names, the
//! table list's filters and sort, the format warning before a Join (S-4),
//! this session's recent games, and the sheet's draft.

use super::{GameMode, GameSummary, Lobby, LobbyRequest, SeatKind};
use crate::i18n::{Lang, Phrase};
use baylee_core::preset::{LoopPolicy, RoomSeatSetup, RoomSetup, TableFormat, TableModes};
use serde::Deserialize;

/// One clock a room may be opened at, as `GET /auth/config` lists them.
/// The first is the default (a room that names none plays it).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ClockPreset {
    /// Its wire name: what `POST /lobby/games` takes as `clock`.
    pub name: String,
    /// Seconds per decision; zero is no decision clock.
    #[serde(default)]
    pub decide_secs: u32,
    /// Seconds a seat may be gone before the house answers for it.
    #[serde(default)]
    pub reconnect_secs: u32,
    /// The gateway's one line about it, in English: shown only for a clock
    /// this client has no words of its own for.
    #[serde(default)]
    pub blurb: String,
}

/// A table's pace, as the listing says it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct TableClock {
    /// Seconds per decision; zero is none.
    #[serde(default)]
    pub decide_secs: u32,
    /// Seconds a seat may be gone.
    #[serde(default)]
    pub reconnect_secs: u32,
}

/// The clocks a client of this build knows by name, used when the gateway
/// has not said (an older one): the ones `GET /auth/config` lists today, in
/// its order — the default (`classic`, three minutes) first, then fifteen
/// seconds to an hour, then `untimed` (owner, 10.10.2026).
#[must_use]
pub fn known_clocks() -> Vec<ClockPreset> {
    [
        ("classic", 180),
        ("bullet", 15),
        ("blitz", 30),
        ("rapid", 45),
        ("quick", 60),
        ("brisk", 90),
        ("standard", 120),
        ("relaxed", 300),
        ("casual", 600),
        ("leisurely", 900),
        ("patient", 1200),
        ("unhurried", 1800),
        ("marathon", 3600),
        ("untimed", 0),
    ]
    .into_iter()
    .map(|(name, decide)| ClockPreset {
        name: name.to_string(),
        decide_secs: decide,
        reconnect_secs: 60,
        blurb: String::new(),
    })
    .collect()
}

/// A clock's name and help line in this client's words, by its wire name;
/// `None` for one it does not know.
fn clock_words(name: &str) -> Option<(Phrase, Phrase)> {
    Some(match name {
        "classic" => (Phrase::ClockClassic, Phrase::ClockClassicHelp),
        "bullet" => (Phrase::ClockBullet, Phrase::ClockBulletHelp),
        "blitz" => (Phrase::ClockBlitz, Phrase::ClockBlitzHelp),
        "rapid" => (Phrase::ClockRapid, Phrase::ClockRapidHelp),
        "quick" => (Phrase::ClockQuick, Phrase::ClockQuickHelp),
        "brisk" => (Phrase::ClockBrisk, Phrase::ClockBriskHelp),
        "standard" => (Phrase::ClockStandard, Phrase::ClockStandardHelp),
        "relaxed" => (Phrase::ClockRelaxed, Phrase::ClockRelaxedHelp),
        "casual" => (Phrase::ClockCasual, Phrase::ClockCasualHelp),
        "leisurely" => (Phrase::ClockLeisurely, Phrase::ClockLeisurelyHelp),
        "patient" => (Phrase::ClockPatient, Phrase::ClockPatientHelp),
        "unhurried" => (Phrase::ClockUnhurried, Phrase::ClockUnhurriedHelp),
        "marathon" => (Phrase::ClockMarathon, Phrase::ClockMarathonHelp),
        "untimed" => (Phrase::ClockUntimed, Phrase::ClockUntimedHelp),
        _ => return None,
    })
}

/// How long a decision may take, in words: "10 min", "30 s".
fn span(lang: Lang, secs: u32) -> String {
    if secs >= 60 && secs.is_multiple_of(60) {
        Phrase::ClockMinutes.fill(lang, &[&(secs / 60).to_string()])
    } else {
        Phrase::ClockSeconds.fill(lang, &[&secs.to_string()])
    }
}

/// Compact duration on the create-table shortcuts, including untimed play.
#[must_use]
pub fn clock_duration(lang: Lang, clock: &ClockPreset) -> String {
    if clock.decide_secs == 0 {
        Phrase::ClockUntimed.text(lang).to_owned()
    } else {
        span(lang, clock.decide_secs)
    }
}

/// How long a running table has been going, compact: "12 min",
/// "1 h 5 min". Whole minutes only: the listing is a snapshot, and
/// seconds would be wrong the moment they were drawn.
#[must_use]
pub fn running_label(lang: Lang, secs: u64) -> String {
    let minutes = secs / 60;
    if minutes < 60 {
        Phrase::RunningMinutes.fill(lang, &[&minutes.to_string()])
    } else {
        Phrase::RunningHours.fill(
            lang,
            &[&(minutes / 60).to_string(), &(minutes % 60).to_string()],
        )
    }
}

/// A clock's label in the segmented control: "casual · 10 min". A name
/// this client knows is said in its language (C3-27); one it does not is
/// the wire's word.
#[must_use]
pub fn clock_label(lang: Lang, clock: &ClockPreset) -> String {
    if clock.name == "untimed" {
        return Phrase::ClockUntimed.text(lang).to_string();
    }
    let name = clock_words(&clock.name).map_or(clock.name.as_str(), |(name, _)| name.text(lang));
    if clock.decide_secs == 0 {
        return name.to_string();
    }
    format!("{name} · {}", span(lang, clock.decide_secs))
}

/// The help line under the clock control: ours for a clock we know, the
/// gateway's blurb for one we do not.
#[must_use]
pub fn clock_help(lang: Lang, clock: &ClockPreset) -> String {
    clock_words(&clock.name).map_or_else(
        || clock.blurb.clone(),
        |(_, help)| help.text(lang).to_string(),
    )
}

/// The draft identifies a preset by index, the request by its wire name.
/// A custom duration is independent of the gateway's list in both places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockChoice<P> {
    /// One of the gateway's clocks.
    Preset(P),
    /// A `decision_timeout_secs` override. Zero disables the clock.
    Seconds(u32),
}

impl ClockChoice<usize> {
    /// Resolve a typed duration without rounding to one of the shortcuts.
    #[must_use]
    pub fn from_seconds(secs: u32, clocks: &[ClockPreset]) -> Option<Self> {
        // POST /lobby/games, docs/protocol.md: zero or ten seconds to an hour.
        if !matches!(secs, 0 | 10..=3600) {
            return None;
        }
        Some(
            clocks
                .iter()
                .position(|c| c.decide_secs == secs)
                .map_or(Self::Seconds(secs), Self::Preset),
        )
    }

    /// The duration shown in the text field.
    #[must_use]
    pub fn seconds(self, clocks: &[ClockPreset]) -> Option<u32> {
        match self {
            Self::Preset(i) => clocks.get(i).map(|c| c.decide_secs),
            Self::Seconds(n) => Some(n),
        }
    }

    /// Move to the next shorter or longer preset, even from a typed duration
    /// between presets. An untimed table comes after every finite duration.
    #[must_use]
    pub fn step(self, clocks: &[ClockPreset], later: bool) -> Self {
        let Some(secs) = self.seconds(clocks) else {
            return Self::Preset(0);
        };
        let order = |n: u32| (n == 0, n);
        let choices = clocks
            .iter()
            .enumerate()
            .map(|(i, c)| (order(c.decide_secs), i));
        let next = if later {
            choices.filter(|(key, _)| *key > order(secs)).min()
        } else {
            choices.filter(|(key, _)| *key < order(secs)).max()
        };
        next.map_or(self, |(_, i)| Self::Preset(i))
    }
}

/// A table's pace in the room's rules rail: the clock it matches by its
/// numbers, else the bare numbers.
#[must_use]
pub fn table_clock_label(lang: Lang, clocks: &[ClockPreset], clock: TableClock) -> String {
    clocks
        .iter()
        .find(|c| c.decide_secs == clock.decide_secs && c.reconnect_secs == clock.reconnect_secs)
        .map_or_else(
            || {
                if clock.decide_secs == 0 {
                    Phrase::ClockUntimed.text(lang).to_string()
                } else {
                    span(lang, clock.decide_secs)
                }
            },
            |c| clock_label(lang, c),
        )
}

/// The table list's filter chips (§4): local over the page the feed sent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "five independent chips, each on or off"
)]
pub struct TableFilter {
    /// Only tables with a chair a person could take.
    pub open_seats: bool,
    /// Only tables without a password.
    pub no_password: bool,
    /// Leave out tables where every other chair is the house AI.
    pub hide_ai_only: bool,
    /// Only tables whose host brought a Commander deck, and mixed tables,
    /// which take one.
    pub commander: bool,
    /// Only two-chair tables.
    pub duel: bool,
}

/// One chip of [`TableFilter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chip {
    /// [`TableFilter::open_seats`].
    OpenSeats,
    /// [`TableFilter::no_password`].
    NoPassword,
    /// [`TableFilter::hide_ai_only`].
    HideAiOnly,
    /// [`TableFilter::commander`].
    Commander,
    /// [`TableFilter::duel`].
    Duel,
}

impl Chip {
    /// Every chip, in the row's order.
    pub const ALL: [Self; 5] = [
        Self::OpenSeats,
        Self::NoPassword,
        Self::HideAiOnly,
        Self::Commander,
        Self::Duel,
    ];

    /// Its label.
    #[must_use]
    pub const fn phrase(self) -> Phrase {
        match self {
            Self::OpenSeats => Phrase::ShellOpenSeats,
            Self::NoPassword => Phrase::ShellNoPassword,
            Self::HideAiOnly => Phrase::PlayHideAiOnly,
            Self::Commander => Phrase::FormatCommander,
            Self::Duel => Phrase::PlayDuel,
        }
    }
}

impl TableFilter {
    /// Whether a chip is on.
    #[must_use]
    pub const fn on(self, chip: Chip) -> bool {
        match chip {
            Chip::OpenSeats => self.open_seats,
            Chip::NoPassword => self.no_password,
            Chip::HideAiOnly => self.hide_ai_only,
            Chip::Commander => self.commander,
            Chip::Duel => self.duel,
        }
    }

    /// Turns a chip over.
    pub fn toggle(&mut self, chip: Chip) {
        let flag = match chip {
            Chip::OpenSeats => &mut self.open_seats,
            Chip::NoPassword => &mut self.no_password,
            Chip::HideAiOnly => &mut self.hide_ai_only,
            Chip::Commander => &mut self.commander,
            Chip::Duel => &mut self.duel,
        };
        *flag = !*flag;
    }

    /// Whether a table passes every chip that is on. The player's own
    /// table always does: hiding it would hide the way back to it.
    #[must_use]
    pub fn admits(self, game: &GameSummary) -> bool {
        if game.seated() || game.yours {
            return true;
        }
        let ai_only = game
            .seats
            .iter()
            .filter(|s| !s.host)
            .all(|s| s.kind == SeatKind::Ai);
        (!self.open_seats || game.joinable())
            && (!self.no_password || !game.locked)
            && (!self.hide_ai_only || !ai_only)
            && (!self.commander
                || (table_format(game).is_some() && super::tablerules::admits(game, "commander")))
            && (!self.duel || game.seats.len() == 2)
    }
}

/// The format the host's deck plays, which is the nearest thing a waiting
/// table has to a format: the game's own is decided at the start.
#[must_use]
pub fn host_format(game: &GameSummary) -> Option<&str> {
    let host = game.seats.iter().find(|s| s.host)?;
    host_plays(&host.format, !host.deck.is_empty(), &game.setup)
}

fn host_plays<'a>(format: &'a str, deck: bool, setup: &RoomSetup) -> Option<&'a str> {
    if format.is_empty() {
        return None;
    }
    // The gateway fills a deckless chair's format with "commander" whatever
    // the room's starting rules are; a non-40-life room whose host has not
    // chosen a deck yet is not a Commander table.
    if !deck && format == "commander" && setup.starting_life != 40 {
        return None;
    }
    Some(format)
}

/// The table format's word: the one the table admits, [`MIXED`] for several
/// ([`super::tablerules::table_words`] names them) and for a mixed table, else
/// [`host_format`], or [`DUEL`] for a twenty-life two-seat table before the
/// host chooses a deck. What the list, the room's title and its rules rail say.
#[must_use]
pub fn table_format(game: &GameSummary) -> Option<&str> {
    // A Two-Headed Giant table has a format of its own, whatever it admits.
    if !game.setup.two_headed_giant
        && let Some(terms) = &game.rules.terms
    {
        match terms.formats.as_slice() {
            [] => {}
            [one] => return Some(&one.format),
            _ => return Some(MIXED),
        }
    }
    let host = game.seats.iter().find(|s| s.host);
    let host = host.map(|host| (host.format.as_str(), !host.deck.is_empty()));
    format_of(&game.setup, game.seats.len(), host)
}

/// [`table_format`] from the rules, the number of chairs, and the host's
/// format with whether a deck says it.
pub(crate) fn format_of<'a>(
    setup: &RoomSetup,
    chairs: usize,
    host: Option<(&'a str, bool)>,
) -> Option<&'a str> {
    let host = host.and_then(|(format, deck)| host_plays(format, deck, setup));
    if setup.two_headed_giant {
        return Some(if setup.starting_life == 60 {
            "commander"
        } else {
            host.filter(|format| *format != "commander")
                .unwrap_or("freeform")
        });
    }
    match setup.format {
        TableFormat::Mixed => Some(MIXED),
        TableFormat::Host => host.or_else(|| {
            (setup.starting_life == 20 && chairs == 2 && !five_land_start(setup, chairs))
                .then_some(DUEL)
        }),
    }
}

const FIVE_BASICS: [&str; 5] = ["Forest", "Island", "Mountain", "Plains", "Swamp"];

// The template can put the five basics on each chair's starting board.
// Five other permanents or basics with counters are a custom board.
fn five_land_start(setup: &RoomSetup, chairs: usize) -> bool {
    setup.modes.five_lands
        || (setup.seats.len() == chairs
            && setup
                .seats
                .iter()
                .all(|s| s.permanents == FIVE_BASICS && s.counters.iter().all(Vec::is_empty)))
}

/// The format every deck of a table is held to; `None` where it takes any.
pub fn held(format: Option<&str>) -> Option<&str> {
    format.filter(|&format| format != DUEL && format != MIXED && format != "freeform")
}

/// The word [`table_format`] says for a mixed table, which
/// [`super::shelf::format_label`] names in the player's language.
pub const MIXED: &str = "mixed";

/// The word [`table_format`] says for a twenty-life two-seat table before
/// the host chooses a deck, which [`super::shelf::format_label`] names in the
/// player's language.
pub const DUEL: &str = "duel";

/// Whether a deck of format `deck` fits a table of format `table`: a mixed
/// table takes every deck, any other the decks of its own format (the room's
/// chip and the warning before a Join, S-4). A deck that does not fit is
/// warned about, never refused.
#[must_use]
pub fn fits(table: &str, deck: &str) -> bool {
    table == MIXED || table == deck
}

/// How the tables list is ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableSort {
    /// The gateway's order: waiting first, newest first.
    #[default]
    Newest,
    /// Most open chairs first.
    OpenSeats,
    /// By name.
    Name,
}

impl TableSort {
    /// Every sort, in the menu's order.
    pub const ALL: [Self; 3] = [Self::Newest, Self::OpenSeats, Self::Name];

    /// Its name in the menu.
    #[must_use]
    pub const fn phrase(self) -> Phrase {
        match self {
            Self::Newest => Phrase::PlaySortNewest,
            Self::OpenSeats => Phrase::PlaySortOpenSeats,
            Self::Name => Phrase::PlaySortName,
        }
    }
}

/// Whether a table should be hidden from the lobby's table list:
/// - Finished (`"over"`) tables are never shown.
/// - Tables the player does not sit at or host (`!(game.seated() || game.yours)`)
///   that cannot be joined or watched — non-waiting or frozen-list tables that
///   are not [`GameSummary::watchable`], such as frozen/restored games or
///   unwatchable private tables — are filtered out.
#[must_use]
pub fn hidden_in_lobby(game: &GameSummary) -> bool {
    if game.state == "over" {
        return true;
    }
    if game.seated() || game.yours {
        return false;
    }
    let frozen_or_started =
        game.state != "waiting" || game.rules.list.as_ref().is_some_and(|list| list.frozen);
    frozen_or_started && !game.watchable()
}

/// The rows shown: indices into `games` that are visible in the lobby and pass
/// `filter`, in `sort`'s order. The player's own table stands first whatever
/// the sort.
#[must_use]
pub fn table_order(games: &[GameSummary], filter: TableFilter, sort: TableSort) -> Vec<usize> {
    let mut shown: Vec<usize> = (0..games.len())
        .filter(|i| !hidden_in_lobby(&games[*i]) && filter.admits(&games[*i]))
        .collect();
    let open = |g: &GameSummary| g.seats.iter().filter(|s| s.open()).count();
    match sort {
        TableSort::Newest => {}
        TableSort::OpenSeats => shown.sort_by_key(|i| std::cmp::Reverse(open(&games[*i]))),
        TableSort::Name => shown.sort_by_key(|i| super::shelf::fold(&games[*i].name)),
    }
    shown.sort_by_key(|i| !(games[*i].seated() || games[*i].yours));
    shown
}

/// Whether a table matches the search box's words: case- and accent-folded
/// tokens matched against the table's name, id, format, and its seated
/// players' names and decks.
#[must_use]
pub fn matches_search(game: &GameSummary, query: &str) -> bool {
    let q = super::shelf::fold(query);
    if q.is_empty() {
        return true;
    }
    let name = super::shelf::fold(&game.name);
    let id = super::shelf::fold(&game.id);
    let admitted = &game.rules.all().formats;
    let fmt = if admitted.is_empty() {
        table_format(game).map_or_default(super::shelf::fold)
    } else {
        let keys: Vec<&str> = admitted.iter().map(|one| one.format.as_str()).collect();
        super::shelf::fold(&keys.join(" "))
    };
    q.split_whitespace().all(|word| {
        name.contains(word)
            || id.contains(word)
            || fmt.contains(word)
            || (game.setup.two_headed_giant && "2hg two-headed giant".contains(word))
            || game.seats.iter().any(|s| {
                s.player
                    .as_deref()
                    .is_some_and(|p| super::shelf::fold(p).contains(word))
                    || super::shelf::fold(&s.deck).contains(word)
                    || (!s.deck.is_empty() && super::shelf::fold(&s.format).contains(word))
            })
    })
}

/// The line before a Join when the next game's deck does not fit the table
/// (S-4): the host brought a deck of another format. Join still works — the
/// room lets the player pick another deck. A mixed table warns nobody.
#[must_use]
pub fn format_warning(lang: Lang, mine: &str, game: &GameSummary) -> Option<String> {
    let named = !game.rules.all().formats.is_empty();
    let duel = !named && table_format(game) == Some(DUEL);
    if mine.is_empty() || duel || super::tablerules::admits(game, mine) || game.seated() {
        return None;
    }
    let theirs = super::tablerules::table_words(lang, game)?;
    Some(Phrase::PlayFormatWarning.fill(lang, &[&super::shelf::format_label(lang, mine), &theirs]))
}

/// How a finished game went, from this player's side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Won.
    Won,
    /// Lost.
    Lost,
    /// A draw, or an ending without a winner.
    Drawn,
}

/// One of this session's finished games (Play's Recent games): nothing of
/// it is stored, so it is gone with the session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentGame {
    /// The game, which `POST /lobby/games/{id}/rematch` takes.
    pub game_id: String,
    /// When it ended, as the client's clock read it (`HH:MM`).
    pub at: String,
    /// Opposing seats, by the names the table used.
    pub opponents: Vec<String>,
    /// How it went.
    pub outcome: Outcome,
    /// The deck this player brought.
    pub deck: String,
    /// The chairs it had, for Edit and rematch.
    pub chairs: usize,
    /// Shared-turn settings for a new room when the gateway cannot
    /// restore the original chairs.
    pub giant: Option<TableDraft>,
    /// The table's name.
    pub name: String,
    /// Whether it was against the house: offline, or `mode: "ai"`.
    pub house: bool,
}

/// How many recent games Play keeps.
pub const RECENT_KEPT: usize = 5;

/// The starting templates of the Create-table sheet: its game types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Template {
    /// 40 life.
    #[default]
    Commander,
    /// 20 life.
    Duel,
    /// 20 life, every seat starts with one of each basic land in play.
    FiveLand,
    /// Decks of every format at one table ([`TableFormat::Mixed`]): nobody
    /// is warned about their deck's format. 20 life for everyone, the basic
    /// game's (CR 103.4), because no one format's number is the table's;
    /// The starting life field or a seat's own life gives a commander deck its
    /// 40.
    Mixed,
    /// Two pairs sharing turns and 30 life per pair.
    TwoHeadedGiant,
}

impl Template {
    /// Every template, in the sheet's order.
    pub const ALL: [Self; 5] = [
        Self::Commander,
        Self::Duel,
        Self::FiveLand,
        Self::Mixed,
        Self::TwoHeadedGiant,
    ];

    /// Its card's title.
    #[must_use]
    pub const fn phrase(self) -> Phrase {
        match self {
            Self::Commander => Phrase::TemplateCommander,
            Self::Duel => Phrase::TemplateDuel,
            Self::FiveLand => Phrase::TemplateFiveLand,
            Self::Mixed => Phrase::TemplateMixed,
            Self::TwoHeadedGiant => Phrase::TemplateGiant,
        }
    }

    /// The life it starts at.
    #[must_use]
    pub const fn life(self) -> i32 {
        match self {
            Self::Commander => 40,
            Self::TwoHeadedGiant => 30,
            Self::Duel | Self::FiveLand | Self::Mixed => 20,
        }
    }

    /// The table format it opens.
    #[must_use]
    pub const fn format(self) -> TableFormat {
        match self {
            Self::Mixed => TableFormat::Mixed,
            Self::Commander | Self::Duel | Self::FiveLand | Self::TwoHeadedGiant => {
                TableFormat::Host
            }
        }
    }
}

mod archenemy;
pub use archenemy::{ArchenemyControl, archenemy_label};
mod hidden;
pub use hidden::hidden_teams_label;

/// Name the reach of spells separately from the deck format.
#[must_use]
pub fn emperor_label(lang: Lang, setup: &RoomSetup) -> Option<String> {
    use baylee_core::preset::{EmperorRange, SpecialGameType};
    let SpecialGameType::Emperor(settings) = setup.game_type.as_ref()? else {
        return None;
    };
    let value = match settings.range {
        EmperorRange::Wide => Phrase::EmperorWide,
        EmperorRange::Official => Phrase::EmperorOfficial,
    };
    Some(format!(
        "{} · {} · {}",
        Phrase::RoleEmperor.text(lang),
        Phrase::EmperorRange.text(lang),
        value.text(lang)
    ))
}

/// The Create-table sheet's choices besides the two text fields (the
/// name and the password are the lobby's own [`super::Field::RoomName`]
/// and [`super::Field::RoomPassword`], so they type like every field).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableDraft {
    /// Settings carried from the sheet to the room and back.
    pub game_type: Option<baylee_core::preset::SpecialGameType>,
    /// Additional modes selected independently of the deck template.
    pub modes: TableModes,
    /// Automatic repetition handling, disabled for a new table.
    pub loop_policy: LoopPolicy,
    /// Chairs, two to eight.
    pub players: usize,
    /// The template chosen.
    pub template: Template,
    /// Starting life.
    pub life: i32,
    /// Free mulligans.
    pub mulligans: u8,
    /// A listed clock or the host's exact duration.
    pub clock: ClockChoice<usize>,
    /// Whether players without a chair may watch the table, where the host
    /// said so here; see [`Self::watchable`].
    pub spectators: Option<bool>,
    /// Which formats it admits, whose bans hold and whether they must be kept
    /// ([`super::tablerules`]).
    pub rules: baylee_cardtext::RulesPick,
    /// Whether a table that names no format reads each deck by its own, where
    /// the host said so; else as the template has it ([`Self::format`]).
    pub mixed: Option<bool>,
}

impl Default for TableDraft {
    fn default() -> Self {
        Self::of(Template::Commander, 4)
    }
}

impl TableDraft {
    /// A draft from a template.
    #[must_use]
    pub fn of(template: Template, players: usize) -> Self {
        Self {
            game_type: None,
            modes: TableModes::default(),
            players: if template == Template::TwoHeadedGiant {
                4
            } else {
                players.clamp(super::MIN_CHAIRS, super::MAX_CHAIRS)
            },
            loop_policy: LoopPolicy::Off,
            template,
            life: template.life(),
            mulligans: RoomSetup::default().free_mulligans,
            clock: ClockChoice::Preset(0),
            spectators: None,
            rules: baylee_cardtext::RulesPick::default(),
            mixed: None,
        }
    }

    /// Whether the table may be watched: what the host said, else as long as
    /// it has no password. Whoever locks a table wants it to themselves, and
    /// one that is open again is watched again.
    #[must_use]
    pub const fn watchable(&self, password: &str) -> bool {
        match self.spectators {
            Some(said) => said,
            None => password.is_empty(),
        }
    }

    /// Picks a template: its life, the rest kept.
    pub fn pick(&mut self, template: Template) {
        self.template = template;
        self.life = template.life();
        self.mixed = None;
        if template == Template::TwoHeadedGiant {
            self.players = 4;
            self.game_type = None;
        } else if template == Template::Duel && self.players > 2 {
            self.set_players(2);
        }
    }

    /// One more or one fewer chair, within two to eight.
    pub fn step_players(&mut self, more: bool) {
        if self.template == Template::TwoHeadedGiant {
            return;
        }
        self.set_players(if more {
            (self.players + 1).min(super::MAX_CHAIRS)
        } else {
            self.players.saturating_sub(1).max(super::MIN_CHAIRS)
        });
    }

    /// How a table that names no format reads a deck's.
    #[must_use]
    pub const fn format(&self) -> TableFormat {
        match self.mixed {
            Some(true) => TableFormat::Mixed,
            Some(false) => TableFormat::Host,
            None => self.template.format(),
        }
    }

    /// The room's rules this draft asks for.
    #[must_use]
    pub fn setup(&self) -> RoomSetup {
        let mut setup = RoomSetup {
            two_headed_giant: self.template == Template::TwoHeadedGiant,
            loop_policy: Some(self.loop_policy),
            starting_life: if self.archenemy().is_some() {
                self.template.life()
            } else {
                self.life.clamp(1, 999)
            },
            free_mulligans: self.mulligans.min(7),
            seats: Vec::new(),
            format: self.format(),
            modes: self.modes.clone(),
            game_type: self.game_type.clone(),
        };
        if self.template == Template::FiveLand && self.archenemy().is_some() {
            setup.modes.five_lands = true;
        } else if self.template == Template::FiveLand && !setup.modes.five_lands {
            setup.seats = (0..self.players)
                .map(|_| RoomSeatSetup {
                    permanents: FIVE_BASICS.map(str::to_string).to_vec(),
                    ..RoomSeatSetup::default()
                })
                .collect();
        }
        setup
    }

    /// The derived line under the template cards: "40 life · 1 free
    /// mulligan".
    #[must_use]
    pub fn summary(&self, lang: Lang) -> String {
        let mut line = archenemy_label(lang, &self.setup()).unwrap_or_else(|| {
            life_label(lang, self.life, self.template == Template::TwoHeadedGiant)
        });
        line.push_str(" · ");
        line.push_str(&Phrase::RulesMulligans.fill_count(lang, usize::from(self.mulligans), &[]));
        if self.template == Template::FiveLand {
            line.push_str(" · ");
            line.push_str(Phrase::RulesFiveLands.text(lang));
        }
        if self.format() == TableFormat::Mixed && self.rules.formats.is_empty() {
            line.push_str(" · ");
            line.push_str(Phrase::RulesMixed.text(lang));
        }
        line
    }
}

/// Display a team total distinctly from a per-player total.
#[must_use]
pub fn life_label(lang: Lang, amount: i32, shared: bool) -> String {
    let phrase = if shared {
        Phrase::TeamLife
    } else {
        Phrase::RulesLife
    };
    phrase.fill(lang, &[&amount.to_string()])
}

impl Lobby {
    /// The clocks the gateway offers; this build's four until it has said.
    #[must_use]
    pub fn clocks(&self) -> Vec<ClockPreset> {
        if self.clocks.is_empty() {
            known_clocks()
        } else {
            self.clocks.clone()
        }
    }

    /// What `GET /auth/config` listed as `clocks`.
    pub fn set_clocks(&mut self, clocks: Vec<ClockPreset>) {
        self.clocks = clocks;
    }

    /// This session's finished games, newest first.
    #[must_use]
    pub fn recent(&self) -> &[RecentGame] {
        &self.recent
    }

    /// Remembers a finished game for Play's Recent games.
    pub fn remember_game(&mut self, game: RecentGame) {
        self.recent.retain(|g| g.game_id != game.game_id);
        self.recent.insert(0, game);
        self.recent.truncate(RECENT_KEPT);
    }

    /// Opens a table from the Create-table sheet: its name and password
    /// from the two fields, the chairs and the clock from the draft. The
    /// rules are applied once the room is open
    /// ([`Self::take_pending_setup`]), because `POST /lobby/games` takes
    /// none.
    pub fn open_table(&mut self, draft: &TableDraft) -> Option<LobbyRequest> {
        let clock = match draft.clock {
            ClockChoice::Preset(i) => self
                .clocks()
                .get(i)
                .map(|c| ClockChoice::Preset(c.name.clone())),
            ClockChoice::Seconds(n) => Some(ClockChoice::Seconds(n)),
        };
        let name = self.field(super::Field::RoomName).trim().to_string();
        let request = self.open_room(GameMode::Open, draft.players, name)?;
        let setup = draft.setup();
        if setup != RoomSetup::default() {
            self.pending_setup = Some(setup);
        }
        self.pending_rules =
            (draft.rules != baylee_cardtext::RulesPick::default()).then(|| draft.rules.clone());
        Some(match request {
            LobbyRequest::CreateGame {
                deck_id,
                mode,
                chairs,
                name,
                password,
                ai,
                ..
            } => LobbyRequest::CreateGame {
                spectators: draft.watchable(&password),
                deck_id,
                mode,
                chairs,
                name,
                password,
                clock,
                ai,
            },
            other => other,
        })
    }

    /// Plays the house at a difficulty (Play's hero): `mode: "ai"`, one
    /// request, the table starting at once.
    pub fn play_house(&mut self, difficulty: &str) -> Option<LobbyRequest> {
        match self.host(GameMode::Ai)? {
            LobbyRequest::CreateGame {
                deck_id,
                mode,
                chairs,
                name,
                password,
                clock,
                spectators,
                ..
            } => Some(LobbyRequest::CreateGame {
                deck_id,
                mode,
                chairs,
                name,
                password,
                clock,
                ai: Some(difficulty.to_string()),
                spectators,
            }),
            other => Some(other),
        }
    }

    /// The room's rules as the sheet's draft, for **Edit rules**: its chairs,
    /// life and mulligans, and the template they read as. `None` unless
    /// this client hosts the room it waits at.
    #[must_use]
    pub fn room_as_draft(&self) -> Option<TableDraft> {
        let draft = self.room_edit.as_ref().filter(|d| d.host)?;
        let setup = &draft.update.setup;
        let lands = five_land_start(setup, draft.update.chairs);
        let template = match (setup.format, setup.starting_life, lands) {
            _ if setup.two_headed_giant => Template::TwoHeadedGiant,
            (TableFormat::Mixed, ..) => Template::Mixed,
            (_, 20, true) => Template::FiveLand,
            (_, 20, false) => Template::Duel,
            _ => Template::Commander,
        };
        let game = self.games.iter().find(|game| game.id == draft.id);
        Some(TableDraft {
            game_type: setup.game_type.clone(),
            modes: setup.modes.clone(),
            rules: game.map_or_default(|game| game.rules.pick()),
            mixed: None,
            loop_policy: setup.loop_policy.unwrap_or(LoopPolicy::Off),
            players: draft.update.chairs,
            template,
            life: setup.starting_life,
            mulligans: setup.free_mulligans,
            clock: ClockChoice::Preset(0),
            spectators: None,
        })
    }

    /// **Apply** from the sheet over a room this client hosts: the chairs,
    /// life and mulligans into the room's draft and out as one update. A
    /// seat's own life or board stays; the five-land start fills the boards
    /// that are empty.
    pub fn apply_table(&mut self, table: &TableDraft) -> Option<LobbyRequest> {
        let draft = self.room_edit.as_mut().filter(|d| d.host)?;
        let update = &mut draft.update;
        let next = table.setup();
        // Moving the template's lands to the switch (e.g. Archenemy)
        // replaces their old board entries. Keep custom starts intact.
        if next.modes.five_lands
            && !update.setup.modes.five_lands
            && five_land_start(&update.setup, update.chairs)
        {
            for seat in &mut update.setup.seats {
                seat.permanents.clear();
                seat.counters.clear();
            }
        }
        update.chairs = table.players.clamp(super::MIN_CHAIRS, super::MAX_CHAIRS);
        update.setup.starting_life = next.starting_life;
        update.setup.modes = next.modes;
        update.setup.game_type.clone_from(&table.game_type);
        update.setup.two_headed_giant = table.template == Template::TwoHeadedGiant;
        if update.setup.two_headed_giant || table.archenemy().is_some() {
            for seat in &mut update.setup.seats {
                seat.life = None;
            }
        }
        update.setup.free_mulligans = table.mulligans.min(7);
        update.setup.format = table.format();
        update.setup.loop_policy = Some(table.loop_policy);
        update
            .setup
            .seats
            .resize_with(update.chairs, RoomSeatSetup::default);
        if table.template == Template::FiveLand && !update.setup.modes.five_lands {
            for seat in &mut update.setup.seats {
                if seat.permanents.is_empty() {
                    seat.permanents = FIVE_BASICS.map(str::to_string).to_vec();
                }
            }
        }
        let id = draft.id.clone();
        let now = self.games.iter().find(|game| game.id == id);
        self.pending_rules = now
            .is_some_and(|game| game.rules.pick() != table.rules)
            .then(|| table.rules.clone());
        self.save_room(false)
    }

    /// The Create-table sheet's rules, once the room it opened is this
    /// host's to edit: written into the room's draft and sent as one
    /// update, and after it what the table holds a deck to. `None` until
    /// then, and after.
    pub fn take_pending_setup(&mut self) -> Option<LobbyRequest> {
        if self.busy {
            return None;
        }
        if self.pending_setup.is_none() {
            let id = self.room_edit.as_ref().filter(|d| d.host)?.id.clone();
            let rules = self.pending_rules.take()?;
            return self.choose_room_rules(&id, rules);
        }
        let draft = self.room_edit.as_mut().filter(|d| d.host)?;
        let setup = self.pending_setup.take()?;
        draft.update.setup = setup;
        self.save_room(false)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_running_table_reads_in_minutes_then_hours() {
        use super::running_label;
        use crate::i18n::Lang;
        assert_eq!(running_label(Lang::En, 0), "0 min");
        assert_eq!(running_label(Lang::En, 12 * 60 + 59), "12 min");
        assert_eq!(running_label(Lang::En, 65 * 60), "1 h 5 min");
        assert_eq!(running_label(Lang::De, 65 * 60), "1 Std. 5 Min.");
        assert_eq!(running_label(Lang::De, 3 * 60), "3 Min.");
    }

    #[test]
    fn a_listing_row_reads_running_secs_and_an_older_gateway_omits_it() {
        let row: super::GameSummary =
            serde_json::from_str(r#"{"id":"g","state":"playing","running_secs":725}"#)
                .expect("row");
        assert_eq!(row.running_secs, Some(725));
        let old: super::GameSummary =
            serde_json::from_str(r#"{"id":"g","state":"playing"}"#).expect("row");
        assert_eq!(old.running_secs, None);
    }

    use super::*;
    use crate::lobby::GameSeat;

    fn table(name: &str, chairs: &[(SeatKind, bool, bool, &str)], locked: bool) -> GameSummary {
        GameSummary {
            id: name.into(),
            name: name.into(),
            state: "waiting".into(),
            locked,
            seats: chairs
                .iter()
                .enumerate()
                .map(|(i, (kind, taken, host, format))| GameSeat {
                    seat: u32::try_from(i).unwrap_or(0),
                    kind: *kind,
                    taken: *taken,
                    host: *host,
                    format: (*format).into(),
                    ..GameSeat::default()
                })
                .collect(),
            ..GameSummary::default()
        }
    }

    #[test]
    fn the_chips_filter_the_page_and_the_sorts_order_it() {
        use SeatKind::{Ai, Human};
        let games = vec![
            table(
                "pod",
                &[
                    (Human, true, true, "commander"),
                    (Human, false, false, ""),
                    (Ai, false, false, ""),
                ],
                true,
            ),
            table(
                "duel",
                &[(Human, true, true, "freeform"), (Human, false, false, "")],
                false,
            ),
            table(
                "bots",
                &[(Human, true, true, "freeform"), (Ai, false, false, "")],
                false,
            ),
            table(
                "full",
                &[(Human, true, true, "commander"), (Human, true, false, "")],
                false,
            ),
        ];
        let all = TableFilter::default();
        assert_eq!(
            table_order(&games, all, TableSort::Newest),
            vec![0, 1, 2, 3]
        );
        let mut f = all;
        f.toggle(Chip::OpenSeats);
        assert_eq!(table_order(&games, f, TableSort::Newest), vec![0, 1]);
        let mut f = all;
        f.toggle(Chip::NoPassword);
        f.toggle(Chip::HideAiOnly);
        assert_eq!(table_order(&games, f, TableSort::Newest), vec![1, 3]);
        let mut f = all;
        f.toggle(Chip::Commander);
        assert_eq!(table_order(&games, f, TableSort::Newest), vec![0, 3]);
        let mut f = all;
        f.toggle(Chip::Duel);
        assert_eq!(table_order(&games, f, TableSort::Name), vec![2, 1, 3]);
        assert_eq!(table_order(&games, all, TableSort::OpenSeats)[0], 0);
    }

    /// The player's own table is never filtered away and stands first.
    #[test]
    fn my_table_survives_every_chip_and_leads() {
        let mut games = vec![
            table("other", &[(SeatKind::Human, false, false, "")], false),
            table("mine", &[(SeatKind::Human, true, true, "")], true),
        ];
        games[1].seats[0].you = true;
        let mut f = TableFilter::default();
        f.toggle(Chip::NoPassword);
        f.toggle(Chip::OpenSeats);
        assert_eq!(table_order(&games, f, TableSort::Name), vec![1, 0]);
    }

    #[test]
    fn a_deck_of_another_format_is_warned_about_before_the_join() {
        let pod = table("pod", &[(SeatKind::Human, true, true, "commander")], false);
        assert_eq!(format_warning(Lang::En, "commander", &pod), None);
        let said = format_warning(Lang::En, "freeform", &pod).expect("a warning");
        assert!(
            said.contains("Freeform") && said.contains("Commander"),
            "{said}"
        );
        let quiet = table("x", &[(SeatKind::Human, true, true, "")], false);
        assert_eq!(format_warning(Lang::En, "freeform", &quiet), None);
    }

    /// The clocks read in the player's language; a name this client does
    /// not know reads as the wire says it, with the gateway's blurb.
    #[test]
    fn clock_labels_are_german_under_de_and_the_wire_s_for_an_unknown_one() {
        let clocks = known_clocks();
        let by = |name: &str| {
            clocks
                .iter()
                .find(|c| c.name == name)
                .unwrap_or_else(|| panic!("{name}"))
        };
        assert_eq!(clock_label(Lang::En, &clocks[0]), "classic · 3 min");
        assert_eq!(clock_label(Lang::De, &clocks[0]), "klassisch · 3 Min.");
        assert_eq!(clock_label(Lang::De, by("casual")), "gemütlich · 10 Min.");
        assert_eq!(clock_label(Lang::De, by("blitz")), "Blitz · 30 s");
        assert_eq!(clock_label(Lang::De, by("untimed")), "ohne Uhr");
        assert_eq!(clock_label(Lang::En, by("bullet")), "bullet · 15 s");
        assert_eq!(clock_label(Lang::En, by("brisk")), "brisk · 90 s");
        assert_eq!(clock_label(Lang::De, by("marathon")), "Marathon · 60 Min.");
        // Every clock this build knows is said in both languages, with a
        // help line of its own rather than the gateway's English blurb.
        for clock in &clocks {
            for lang in [Lang::En, Lang::De] {
                assert!(!clock_label(lang, clock).is_empty(), "{}", clock.name);
                assert!(!clock_help(lang, clock).is_empty(), "{}", clock.name);
            }
            assert_ne!(
                clock_help(Lang::De, clock),
                clock_help(Lang::En, clock),
                "{}",
                clock.name
            );
        }
        let odd = ClockPreset {
            name: "glacial".into(),
            decide_secs: 1800,
            reconnect_secs: 60,
            blurb: "half an hour".into(),
        };
        assert_eq!(clock_label(Lang::De, &odd), "glacial · 30 Min.");
        assert_eq!(clock_help(Lang::De, &odd), "half an hour");
        assert_ne!(
            clock_help(Lang::De, &clocks[0]),
            clock_help(Lang::En, &clocks[0])
        );
        assert_eq!(
            table_clock_label(
                Lang::En,
                &clocks,
                TableClock {
                    decide_secs: 120,
                    reconnect_secs: 60
                }
            ),
            "standard · 2 min"
        );
    }

    /// The Create-table sheet opens on three minutes a decision (owner,
    /// 08.10.2026), the clock a room naming none plays, and still offers
    /// every pace it offered before.
    #[test]
    fn a_new_table_is_three_minutes_a_decision() {
        let draft = TableDraft::default();
        assert_eq!(draft.loop_policy, LoopPolicy::Off);
        assert_eq!(draft.setup().loop_policy, Some(LoopPolicy::Off));
        let clocks = known_clocks();
        assert_eq!(draft.clock, ClockChoice::Preset(0));
        assert_eq!(clocks[0].name, "classic");
        assert_eq!(
            draft.clock.seconds(&clocks),
            Some(baylee_core::preset::HouseRules::default().decision_timeout_secs)
        );
        assert_eq!(draft.clock.seconds(&clocks), Some(180));
        let names: Vec<&str> = clocks.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "classic",
                "bullet",
                "blitz",
                "rapid",
                "quick",
                "brisk",
                "standard",
                "relaxed",
                "casual",
                "leisurely",
                "patient",
                "unhurried",
                "marathon",
                "untimed",
            ],
            "the gateway's list, in its order (`clock::PRESETS`)"
        );
    }

    #[test]
    fn the_clock_stepper_orders_durations_without_changing_the_wire_indices() {
        use ClockChoice::{Preset, Seconds};
        let mut clocks = known_clocks();
        assert_eq!(Preset(0).step(&clocks, true).seconds(&clocks), Some(300));
        assert_eq!(Preset(0).step(&clocks, false).seconds(&clocks), Some(120));
        clocks.reverse();
        assert_eq!(Preset(0).step(&clocks, true), Preset(0));
        assert_eq!(Preset(0).step(&clocks, false), Preset(1));
        assert_eq!(Preset(1).step(&clocks, true), Preset(0));
        assert_eq!(Seconds(77).step(&clocks, true).seconds(&clocks), Some(90));
        assert_eq!(Seconds(77).step(&clocks, false).seconds(&clocks), Some(60));
        let fastest = clocks.iter().position(|c| c.decide_secs == 15).unwrap();
        assert_eq!(Preset(fastest).step(&clocks, false), Preset(fastest));
        assert_eq!(Preset(0).step(&[], true), Preset(0));
    }

    /// A mixed table (owner, 10.10.2026) is said as such, warns nobody
    /// about their deck's format, fits every deck in the room, and passes
    /// the Commander chip, because it takes a Commander deck.
    #[test]
    fn a_mixed_table_warns_nobody_and_fits_every_deck() {
        let mut pod = table("pod", &[(SeatKind::Human, true, true, "commander")], false);
        assert!(format_warning(Lang::En, "freeform", &pod).is_some());
        pod.setup.format = TableFormat::Mixed;
        assert_eq!(table_format(&pod), Some(MIXED));
        assert_eq!(host_format(&pod), Some("commander"), "the host's is kept");
        for mine in ["freeform", "commander", "highlander"] {
            assert_eq!(format_warning(Lang::En, mine, &pod), None, "{mine}");
            assert!(fits(MIXED, mine));
        }
        assert!(!fits("commander", "freeform"));
        assert_eq!(super::super::shelf::format_label(Lang::En, MIXED), "Mixed");
        assert_eq!(
            super::super::shelf::format_label(Lang::De, MIXED),
            "Gemischt"
        );
        let mut f = TableFilter::default();
        f.toggle(Chip::Commander);
        let mut sixty = table("sixty", &[(SeatKind::Human, true, true, "freeform")], false);
        assert!(!f.admits(&sixty));
        sixty.setup.format = TableFormat::Mixed;
        assert!(f.admits(&sixty), "a mixed table takes a Commander deck");
        // A room that predates table formats reads as it always did.
        let old: GameSummary =
            serde_json::from_str(r#"{"id":"g","state":"waiting","setup":{"starting_life":40}}"#)
                .expect("row");
        assert_eq!(old.setup.format, TableFormat::Host);
    }

    #[test]
    fn the_mixed_template_opens_a_mixed_table_at_twenty_life() {
        let mut d = TableDraft::default();
        assert_eq!(d.setup().format, TableFormat::Host);
        d.pick(Template::Mixed);
        let setup = d.setup();
        assert_eq!(setup.format, TableFormat::Mixed);
        assert_eq!(setup.starting_life, 20);
        assert!(setup.seats.is_empty());
        assert_eq!(d.players, 4, "Mixed keeps the chairs");
        assert_eq!(
            d.summary(Lang::En),
            "20 life · 1 free mulligan · decks of any format"
        );
        assert_eq!(Template::ALL.len(), 5);
        for template in Template::ALL {
            assert_ne!(
                template.phrase().text(Lang::De),
                "",
                "{template:?} has a German name"
            );
        }
        d.pick(Template::Duel);
        assert_eq!(
            d.setup().format,
            TableFormat::Host,
            "picking back clears it"
        );
    }

    #[test]
    fn five_land_template_does_not_deal_the_lands_twice() {
        let mut draft = TableDraft::of(Template::FiveLand, 2);
        draft.modes = TableModes::supported();
        let setup = draft.setup();
        assert!(setup.modes.five_lands);
        assert!(setup.seats.iter().all(|seat| seat.permanents.is_empty()));
        assert_eq!(format_of(&setup, 2, None), None);
    }

    #[test]
    fn a_custom_board_is_not_the_five_land_template() {
        let mut setup = TableDraft::of(Template::FiveLand, 3).setup();
        assert!(five_land_start(&setup, 3));
        assert!(!five_land_start(&setup, 4));
        setup.seats[0].permanents[0] = "Grizzly Bears".into();
        assert!(!five_land_start(&setup, 3));
    }

    #[test]
    fn giant_keeps_the_tables_independent_switches() {
        let mut draft = TableDraft::of(Template::Duel, 2);
        draft.modes = TableModes::supported();
        draft.pick(Template::TwoHeadedGiant);
        let setup = draft.setup();
        assert_eq!(setup.modes, TableModes::supported());
        setup.validate_for_host(4).unwrap();
    }

    #[test]
    fn giant_selects_two_pairs_and_leaves_other_team_games_unchanged() {
        let mut draft = TableDraft::of(Template::Duel, 2);
        draft.pick(Template::TwoHeadedGiant);
        draft.step_players(true);
        assert_eq!(draft.players, 4);
        assert_eq!(draft.setup().starting_life, 30);
        assert!(draft.setup().two_headed_giant);
        assert!(draft.setup().validate(4).is_ok());
        assert!(draft.summary(Lang::En).contains("30 shared life"));
        draft.pick(Template::Commander);
        assert!(!draft.setup().two_headed_giant);
        assert_eq!(draft.life, 40);
    }

    #[test]
    fn a_draft_makes_the_rules_its_template_names() {
        let mut d = TableDraft::default();
        assert_eq!(
            d.setup(),
            RoomSetup {
                loop_policy: Some(LoopPolicy::Off),
                ..RoomSetup::default()
            },
            "Commander is the room's default"
        );
        d.pick(Template::Duel);
        assert_eq!((d.players, d.setup().starting_life), (2, 20));
        d.pick(Template::FiveLand);
        d.step_players(true);
        let setup = d.setup();
        assert_eq!(setup.seats.len(), 3);
        assert_eq!(setup.seats[2].permanents.len(), 5);
        for _ in 0..20 {
            d.step_players(true);
        }
        assert_eq!(d.players, 8);
        assert_eq!(
            d.summary(Lang::En),
            "20 life · 1 free mulligan · five lands in play"
        );
    }

    #[test]
    fn recent_games_keep_the_newest_five() {
        let mut lobby = Lobby::new();
        for i in 0..7 {
            lobby.remember_game(RecentGame {
                game_id: i.to_string(),
                at: "14:02".into(),
                opponents: vec![],
                outcome: Outcome::Won,
                deck: String::new(),
                chairs: 2,
                giant: None,
                name: String::new(),
                house: true,
            });
        }
        assert_eq!(lobby.recent().len(), RECENT_KEPT);
        assert_eq!(lobby.recent()[0].game_id, "6");
    }

    #[test]
    fn a_duel_20_table_before_a_host_deck_is_labelled_duel_not_commander() {
        let mut draft = TableDraft::default();
        draft.pick(Template::Duel);
        let mut duel = table(
            "duel20",
            &[
                (SeatKind::Human, true, true, "commander"),
                (SeatKind::Human, false, false, ""),
            ],
            false,
        );
        duel.setup = draft.setup();
        assert_eq!(host_format(&duel), None);
        assert_eq!(table_format(&duel), Some(DUEL));
        assert_eq!(super::super::shelf::format_label(Lang::En, DUEL), "Duel");
        assert_eq!(super::super::shelf::format_label(Lang::De, DUEL), "Duell");
        assert_eq!(format_warning(Lang::En, "standard", &duel), None);
        assert!(!matches_search(&duel, "commander"));
        assert!(matches_search(&duel, "duel"));

        let mut commander_chip = TableFilter::default();
        commander_chip.toggle(Chip::Commander);
        assert!(!commander_chip.admits(&duel));
        let mut duel_chip = TableFilter::default();
        duel_chip.toggle(Chip::Duel);
        assert!(duel_chip.admits(&duel));

        // Once the host picks a real deck, its format names the table.
        duel.seats[0].deck = "Burn".into();
        duel.seats[0].format = "standard".into();
        assert_eq!(table_format(&duel), Some("standard"));
        assert!(format_warning(Lang::En, "commander", &duel).is_some());

        // A five-land 20-life table without a host deck is not Commander either.
        draft.pick(Template::FiveLand);
        let mut lands = table(
            "lands",
            &[
                (SeatKind::Human, true, true, "commander"),
                (SeatKind::Human, false, false, ""),
            ],
            false,
        );
        lands.setup = draft.setup();
        assert_eq!(table_format(&lands), None);
    }

    #[test]
    fn frozen_over_and_unwatchable_stranger_tables_are_hidden_from_lobby() {
        use crate::lobby::{TableList, TableRules};
        use SeatKind::Human;

        let waiting = table(
            "waiting",
            &[(Human, true, true, ""), (Human, false, false, "")],
            false,
        );
        let mut watchable = table(
            "watchable",
            &[(Human, true, true, ""), (Human, true, false, "")],
            false,
        );
        watchable.state = "playing".into();
        watchable.spectators_allowed = true;
        watchable.rules = TableRules {
            format: None,
            list: Some(TableList {
                frozen: true,
                ..TableList::default()
            }),
            terms: None,
        };

        let mut frozen_playing = table(
            "frozen-playing",
            &[(Human, true, true, ""), (Human, true, false, "")],
            false,
        );
        frozen_playing.state = "playing".into();
        frozen_playing.spectators_allowed = false;

        let mut frozen_rules = table(
            "frozen-rules",
            &[(Human, true, true, ""), (Human, false, false, "")],
            false,
        );
        frozen_rules.rules = TableRules {
            format: None,
            list: Some(TableList {
                frozen: true,
                ..TableList::default()
            }),
            terms: None,
        };

        let mut over = table(
            "over",
            &[(Human, true, true, ""), (Human, true, false, "")],
            false,
        );
        over.state = "over".into();
        over.yours = true;

        let mut my_playing = table(
            "my-playing",
            &[(Human, true, true, ""), (Human, true, false, "")],
            false,
        );
        my_playing.state = "playing".into();
        my_playing.spectators_allowed = false;
        my_playing.seats[0].you = true;

        assert!(!hidden_in_lobby(&waiting));
        assert!(!hidden_in_lobby(&watchable));
        assert!(hidden_in_lobby(&frozen_playing));
        assert!(hidden_in_lobby(&frozen_rules));
        assert!(hidden_in_lobby(&over));
        assert!(!hidden_in_lobby(&my_playing));

        let games = vec![
            waiting,
            watchable,
            frozen_playing,
            frozen_rules,
            over,
            my_playing,
        ];
        // `my_playing` leads, followed by `waiting` and `watchable`; frozen & over are absent.
        assert_eq!(
            table_order(&games, TableFilter::default(), TableSort::Newest),
            vec![5, 0, 1]
        );
    }
}
