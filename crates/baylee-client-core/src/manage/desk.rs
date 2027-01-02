//! The administration's page without its pixels (`docs/client-lobby/admin.md`
//! §"Administration"): which section is in front, what of the answers it
//! shows and in which words, what a press does to it, and the question before
//! an order.
//!
//! [`Desk::sheet`] says the whole page in the terms of [`sheet`]; the client
//! draws them and tells [`Desk::press`] what was pressed. What a page names
//! while it is said is what it wants to know ([`wanted`]), so nothing is asked
//! for that nobody looks at.

pub mod attachment;
pub mod central_orders;
pub mod code;
mod form;
pub mod moments;
pub mod office;
pub mod orders;
pub mod own;
mod pages;
pub mod plot;
pub mod prose;
mod seated;
pub mod section;
pub mod sheet;
pub mod table;
pub mod wanted;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::i18n::{Lang, Phrase};
use crate::manage::asks::{HOURS, HOURS_IN_MEMORY, PERIODS, Question};
use crate::manage::card_use::CardList;
use crate::manage::cards::Coverage;
use crate::manage::central::{AiSettings, Id, ReportState};
use crate::manage::games::{Game, Played};
use crate::manage::log::Level;
use crate::manage::wanted_cards::Which;
use crate::manage::{History, say};

use moments::Clock;
use orders::{Asked, Deed, Intent, Reach};
use section::{Rights, Section, Side};
use sheet::{Block, Control, State, Tone};
use table::View;
use wanted::{Answered, Answers, AtCentral, Seats, Slot, Trouble, Wanted};

/// How long a line about something done stands, in seconds.
const SAID_FOR: f64 = 8.0;
/// How long nothing was typed before a server is asked for it, in seconds.
const TYPED_FOR: f64 = 0.4;

/// One thing looked at closely.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    /// A table that is open or played.
    Table(String),
    /// A finished game, as the list had it.
    Game(Box<Game>),
    /// An account of the gateway.
    Player(String),
    /// A deck it keeps there.
    Deck {
        /// The account.
        player: String,
        /// The deck.
        deck: String,
    },
    /// A set.
    Set(String),
    /// An account of Central.
    Account(Id),
    /// An AI player.
    Ai(Id),
    /// A bug report.
    Report(Id),
    /// One report attachment, read only on demand.
    Attachment(Id, bool),
    /// One registered gateway and its recent activity.
    Gateway(Id),
    /// A row of a table: all it says, also what a narrow table leaves out.
    Line {
        /// The section the table is in.
        section: Section,
        /// What was looked at closely there.
        under: Option<Box<Detail>>,
        /// Which table.
        table: &'static str,
        /// Which row.
        key: String,
    },
}

impl Detail {
    /// The section it belongs to.
    #[must_use]
    pub const fn section(&self) -> Section {
        match self {
            Self::Table(_) => Section::Tables,
            Self::Game(_) => Section::Games,
            Self::Player(_) | Self::Deck { .. } => Section::Players,
            Self::Set(_) => Section::Cards,
            Self::Account(_) => Section::Accounts,
            Self::Ai(_) => Section::AiPlayers,
            Self::Report(_) | Self::Attachment(..) => Section::Reports,
            Self::Gateway(_) => Section::Gateways,
            Self::Line { section, .. } => *section,
        }
    }
}

/// What a press on the page asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Another section.
    Section(Section),
    /// Another part of the one in front.
    Part(u8),
    /// Another period.
    Days(u16),
    /// Another stretch of the server's day.
    Hours(u16),
    /// One thing closely.
    Open(Detail),
    /// Back from it.
    Back,
    /// A table by one of its columns.
    Sort {
        /// Which table.
        table: &'static str,
        /// Which column.
        column: usize,
        /// It is one of numbers, which begins with the most.
        number: bool,
    },
    /// Another page of a table.
    Page {
        /// Which table.
        table: &'static str,
        /// Which page.
        to: usize,
    },
    /// More rows of a table from its server.
    Further(&'static str),
    /// A table as text.
    Copy(&'static str),
    /// These words as text.
    Words(String),
    /// A chart as a table, and back.
    AsTable(&'static str),
    /// Finished games of a kind.
    Kind(Option<Played>),
    /// Finished games of a format.
    Format(Option<String>),
    /// Finished games of a day, counted from 1970.
    Day(Option<i64>),
    /// The section of finished games, on that day.
    GamesOf(i64),
    /// Another list of cards.
    List(CardList),
    /// Cards of a coverage.
    Coverage(Option<Coverage>),
    /// Others of the cards decks wait for.
    Waiting(Which),
    /// Games among people alone.
    PeopleOnly(bool),
    /// Ranked games by who sat there.
    Seats(Seats),
    /// The format of the ladder.
    Ladder(Option<String>),
    /// Reports in a state.
    Reports(Option<ReportState>),
    /// What went wrong over so many days.
    ErrorDays(u16),
    /// The log's lines from this level on.
    Level(Level),
    /// The log's lines with these words.
    Lines(String),
    /// The settings of the AI players as they shall be; not sent yet.
    Settings(AiSettings),
    /// The settings as they are.
    Unsettled,
    /// The question before something is done.
    Ask(Intent),
    /// Follows a game unseen.
    Follow(String),
    /// Asks again for what did not come.
    Retry,
    /// Opens a page of the web.
    Link(&'static str),
    /// Chooses in the question.
    Choose {
        /// Which of its picks.
        pick: usize,
        /// Which option.
        option: usize,
    },
    /// Does what was asked about.
    Go,
    /// Does it not.
    Cancel,
    /// Clear a one-time credential from the page.
    DismissReceipt,
    /// Copy the credential while it is in view.
    CopyReceipt,
    /// Choose a server-side filter.
    Criteria(&'static str, office::Private),
    /// Open a panel on this account without changing the list behind it.
    AccountPanel(u8),
    /// Include or exclude a report in a bulk change.
    Mark(Id),
    /// Visit an adjacent report, keeping a single way back.
    Neighbour(Id, bool),
}

/// What a press makes the client do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Puts text on the clipboard.
    Copy(String),
    /// Has something done.
    Do(Deed),
    /// Follows a game unseen.
    Follow(String),
    /// Opens a page of the web.
    Link(&'static str),
    /// The search is empty again.
    Cleared,
    /// This stands in the search now.
    Typed(String),
}

/// A line about the last thing done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What it says.
    pub text: String,
    /// How it is meant.
    pub tone: Tone,
}

/// What the lists show.
#[derive(Clone, Debug)]
struct Filters {
    kind: Option<Played>,
    format: Option<String>,
    day: Option<i64>,
    list: CardList,
    coverage: Option<Coverage>,
    wanted: Which,
    people_only: bool,
    seats: Seats,
    ladder: Option<String>,
    reports: Option<ReportState>,
    error_days: u16,
    level: Level,
}

impl Default for Filters {
    fn default() -> Self {
        Self {
            kind: None,
            format: None,
            day: None,
            list: CardList::default(),
            coverage: None,
            wanted: Which::default(),
            people_only: false,
            seats: Seats::default(),
            ladder: None,
            reports: None,
            error_days: 7,
            level: Level::default(),
        }
    }
}

/// A page said.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// The section.
    pub section: Section,
    /// The controls over it: the period, what is shown, the search.
    pub controls: Vec<Control>,
    /// Its parts.
    pub blocks: Vec<Block>,
    /// When the oldest of what it shows came, in Unix seconds.
    pub as_of: Option<i64>,
    /// What it shows is not from now, and why.
    pub stale: Option<String>,
    /// What it wants to know.
    pub wants: Vec<Wanted>,
}

/// The page.
#[derive(Clone, Debug)]
pub struct Desk {
    office: office::Office,
    rights: Rights,
    section: Section,
    detail: Option<Detail>,
    /// Where one came from into a detail.
    trail: Vec<(Section, Option<Detail>)>,
    days: u16,
    hours: u16,
    parts: BTreeMap<Section, u8>,
    views: BTreeMap<&'static str, View>,
    as_tables: BTreeSet<&'static str>,
    filters: Filters,
    find: String,
    /// What a server is asked to search for.
    sought: String,
    typed_at: f64,
    /// Sections their server does not have.
    gone: BTreeSet<Section>,
    /// The gateway is from before 0.5.3.
    older: bool,
    answers: Answers,
    history: History,
    /// The settings of the AI players, changed and not sent.
    draft: Option<AiSettings>,
    asked: Option<Asked>,
    /// The orders on their way.
    ordered: Vec<Asked>,
    said: Option<Line>,
    said_until: f64,
    /// When the section in front was opened.
    opened: f64,
    /// When they were here last, in Unix seconds; none on the first visit.
    since: Option<i64>,
    revision: u64,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            rights: Rights::default(),
            office: office::Office::default(),
            section: Section::default(),
            detail: None,
            trail: Vec::new(),
            days: 30,
            hours: 24,
            parts: BTreeMap::new(),
            views: BTreeMap::new(),
            as_tables: BTreeSet::new(),
            filters: Filters::default(),
            find: String::new(),
            sought: String::new(),
            typed_at: 0.0,
            gone: BTreeSet::new(),
            older: false,
            answers: Answers::default(),
            history: History::default(),
            draft: None,
            asked: None,
            ordered: Vec::new(),
            said: None,
            said_until: 0.0,
            opened: 0.0,
            since: None,
            revision: 0,
        }
    }
}

impl Desk {
    /// Counts what changed, for the drawing.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// The section in front.
    #[must_use]
    pub const fn section(&self) -> Section {
        self.section
    }

    /// What is looked at closely.
    #[must_use]
    pub const fn detail(&self) -> Option<&Detail> {
        self.detail.as_ref()
    }

    /// Where on the page one is: the section, what is looked at closely, and
    /// the part of it.
    #[must_use]
    pub fn place(&self) -> (Section, Option<Detail>, u8) {
        let part = self.parts.get(&self.section).copied().unwrap_or(0);
        (self.section, self.detail.clone(), part)
    }

    /// What is typed into the search.
    #[must_use]
    pub fn find(&self) -> &str {
        &self.find
    }

    /// The question that stands.
    #[must_use]
    pub const fn asked(&self) -> Option<&Asked> {
        self.asked.as_ref()
    }

    /// The line about the last thing done.
    #[must_use]
    pub const fn said(&self) -> Option<&Line> {
        self.said.as_ref()
    }

    /// What is known of the answers.
    #[must_use]
    pub const fn answers(&self) -> &Answers {
        &self.answers
    }

    /// The rights it shows its sections by.
    #[must_use]
    pub const fn rights(&self) -> Rights {
        self.rights
    }

    /// What the gateway calls itself, once it said so.
    #[must_use]
    pub fn gateway_name(&self) -> Option<&str> {
        match self.answers.of(&Wanted::Overview)?.answer()? {
            Answered::Overview(overview) => overview.stats.gateway.name.as_deref(),
            _ => None,
        }
    }

    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// What the account may see now.
    pub fn grant(&mut self, rights: Rights) {
        if self.rights != rights {
            if self.rights.central == Some(true) && rights.central != Some(true) {
                *self = self.put_away();
            }
            self.rights = rights;
            self.keep_to_the_sections();
            self.changed();
        }
    }

    /// The page is opened, or one of its sections: what is old is asked for
    /// again.
    pub fn opened(&mut self, now: f64) {
        self.opened = now;
        self.changed();
    }

    /// Read the visible page again, keeping its last answers while it loads.
    pub fn refresh(&mut self, sheet: &Sheet) {
        for wanted in &sheet.wants {
            self.answers.refresh(wanted);
        }
    }

    /// When the reader was here last, before this visit ([`Visit::since`]).
    pub fn last_here(&mut self, since: Option<i64>) {
        if self.since != since {
            self.since = since;
            self.changed();
        }
    }

    /// The page put away: where one was stays, and nothing of what was read.
    #[must_use]
    pub fn put_away(&self) -> Self {
        Self {
            rights: self.rights,
            section: self.section,
            days: self.days,
            hours: self.hours,
            parts: self.parts.clone(),
            as_tables: self.as_tables.clone(),
            since: self.since,
            revision: self.revision.wrapping_add(1),
            ..Self::default()
        }
    }

    /// The sections of the list, as far as is known: the gateway's, then
    /// Central's, and on either side those under one heading together.
    #[must_use]
    pub fn sections(&self) -> Vec<Section> {
        let mut sections: Vec<Section> = Section::ALL
            .into_iter()
            .filter(|section| {
                *section == self.section && self.may(*section)
                    || self.may(*section) && !self.gone.contains(section)
            })
            .collect();
        sections
            .sort_by_key(|section| (section.side() == Side::Central, section.group().heading()));
        sections
    }

    fn may(&self, section: Section) -> bool {
        match section.side() {
            Side::Gateway => self.rights.gateway && (!self.older || section.of_old()),
            Side::Central => self.rights.central == Some(true),
        }
    }

    fn keep_to_the_sections(&mut self) {
        if !self.may(self.section)
            && let Some(first) = self.sections().first()
        {
            self.section = *first;
            self.detail = None;
            self.trail.clear();
            self.asked = None;
        }
    }

    /// `text` stands in the search.
    pub fn typed(&mut self, text: &str, now: f64) {
        if self.find != text {
            text.clone_into(&mut self.find);
            self.typed_at = now;
            for view in self.views.values_mut() {
                view.page = 0;
                view.further = 0;
            }
            self.changed();
        }
    }

    /// Time passes: a line goes, and what was typed is searched for.
    pub fn tick(&mut self, now: f64) {
        if self.said.is_some() && now >= self.said_until {
            self.said = None;
            self.changed();
        }
        if self.sought != self.find && now >= self.typed_at + TYPED_FOR {
            self.sought = self.find.clone();
            self.changed();
        }
    }

    /// Says a line for a while.
    pub fn say(&mut self, text: String, tone: Tone, now: f64) {
        self.said = Some(Line { text, tone });
        self.said_until = now + SAID_FOR;
        self.changed();
    }

    /// Which of `wants` is asked for now. Each of them counts as asked.
    pub fn due(&mut self, wants: &[Wanted], now: f64) -> Vec<Wanted> {
        let reads_on = self.reads_the_log();
        let mut due = Vec::new();
        for wanted in wants {
            let stays = reads_on && self.has_lines(wanted);
            if !stays && self.answers.due(wanted, now, self.opened) {
                due.push(wanted.clone());
            }
        }
        due
    }

    /// Whether somebody reads back in the log or looks at one of its lines: new
    /// lines would push what they read away under them.
    fn reads_the_log(&self) -> bool {
        self.view_of("log").further > 0
            || matches!(
                self.detail,
                Some(Detail::Line {
                    section: Section::Log,
                    ..
                })
            )
    }

    fn has_lines(&self, wanted: &Wanted) -> bool {
        matches!(wanted, Wanted::Gateway(Question::Log { .. }))
            && self.answers.of(wanted).and_then(Slot::answer).is_some()
    }

    /// `wanted` was asked for.
    pub fn sent(&mut self, wanted: &Wanted) {
        self.answers.sent(wanted);
    }

    /// The last moment measured, from which on the next measurements are asked
    /// for.
    #[must_use]
    pub fn measured_until(&self) -> Option<u64> {
        self.history.since()
    }

    /// Takes in what came of asking for `wanted`.
    pub fn take(&mut self, wanted: &Wanted, answer: Result<Answered, Trouble>, now: f64) {
        if wanted.side() == Side::Central && self.rights.central == Some(false)
            || matches!(
                wanted,
                Wanted::Central(AtCentral::Read(_) | AtCentral::File(..))
            ) && self.rights.central != Some(true)
        {
            return;
        }
        self.changed();
        if let Wanted::Central(AtCentral::Read(read)) = wanted
            && read.draft()
        {
            self.office.outcome = Some(match answer {
                Ok(Answered::Read(value)) => Ok(value),
                Err(trouble) => Err(trouble),
                _ => Err(Trouble::Unfit),
            });
            self.answers.finish(wanted);
            return;
        }
        match &answer {
            Ok(Answered::Metrics(metrics)) => self.history.take(metrics),
            Err(Trouble::Missing) => self.misses(wanted),
            &Err(trouble) if trouble.ends() && wanted.side() == Side::Gateway => {
                // What was read under a right that is over is shown no longer.
                self.answers.end(Side::Gateway, trouble, now);
                self.history = History::default();
                self.asked = None;
            }
            Ok(_) | Err(_) => {}
        }
        if answer.is_ok() && *wanted == Wanted::Central(AtCentral::Overview) {
            self.rights.central = Some(true);
        }
        self.answers.take(wanted, now, answer);
        self.keep_to_the_sections();
    }

    /// Its server does not have `wanted`: the section that lives of it goes.
    fn misses(&mut self, wanted: &Wanted) {
        let section = match wanted {
            Wanted::Gateway(question) => match question {
                Question::Tables => {
                    self.older = true;
                    return;
                }
                Question::Statistics { .. } => Section::Statistics,
                Question::CardUse { .. } => Section::CardUse,
                Question::WantedCards { .. } => Section::WantedCards,
                Question::Balance { .. } => Section::Balance,
                Question::People { .. } => Section::Hours,
                Question::Connections { .. } => Section::Connections,
                Question::AiResults { .. } => Section::Ai,
                Question::Games(_) => Section::Games,
                Question::Cards { .. } | Question::Sets => Section::Cards,
                Question::Announcements => Section::Notices,
                Question::Database => Section::Database,
                Question::Log { .. } | Question::Errors { .. } => Section::Log,
                _ => return,
            },
            Wanted::Central(question) => match question {
                AtCentral::Overview => {
                    self.grant(Rights {
                        gateway: self.rights.gateway,
                        central: Some(false),
                    });
                    return;
                }
                AtCentral::Statistics(_) => Section::Central,
                AtCentral::Ladder(_) => Section::Ladder,
                AtCentral::Games { .. } => Section::Matches,
                AtCentral::Accounts { .. } => Section::Accounts,
                AtCentral::AiPlayers => Section::AiPlayers,
                AtCentral::Seasons => Section::Seasons,
                AtCentral::Reports { .. } => Section::Reports,
                AtCentral::Challenges(_) => Section::Challenges,
                AtCentral::ChatHealth(_) => Section::Chat,
                AtCentral::Gateways { .. } => Section::Gateways,
                AtCentral::Audit { .. } => Section::Audit,
                _ => return,
            },
            _ => return,
        };
        self.gone.insert(section);
    }

    fn turn_to(&mut self, section: Section, now: f64) {
        self.office.clear_receipt();
        self.section = section;
        self.detail = None;
        self.trail.clear();
        self.opened = now;
        self.first_page("log");
    }

    fn cleared(&mut self) -> Option<Effect> {
        let had = !self.find.is_empty();
        self.find.clear();
        self.sought.clear();
        had.then_some(Effect::Cleared)
    }

    fn view(&mut self, table: &'static str) -> &mut View {
        self.views.entry(table).or_default()
    }

    fn first_page(&mut self, table: &'static str) {
        let view = self.view(table);
        view.page = 0;
        view.further = 0;
    }

    /// Carries out a press. `text` is what stands in the question's field.
    #[expect(clippy::too_many_lines, reason = "one list: a press, what it does")]
    pub fn press(
        &mut self,
        act: Act,
        text: &str,
        lang: Lang,
        clock: Clock,
        now: f64,
    ) -> Vec<Effect> {
        self.changed();
        match act {
            Act::DismissReceipt => self.office.clear_receipt(),
            Act::CopyReceipt => return self.office.copy(),
            Act::Criteria("people", value) => {
                self.office.people = value;
                self.first_page("central-accounts");
            }
            Act::Criteria("reports", value) => {
                if self.section != Section::Reports {
                    self.turn_to(Section::Reports, now);
                }
                self.office.reports = value;
                self.office.selection.clear();
                self.parts.insert(Section::Reports, 0);
                self.filters.reports = None;
                self.first_page("reports");
                let query = self.office.reports.0["q"].as_str().unwrap_or("").to_owned();
                self.find.clone_from(&query);
                self.sought.clone_from(&query);
                return vec![Effect::Typed(query)];
            }
            Act::Criteria(_, _) => {}
            Act::Mark(id) => {
                let marked = &mut self.office.selection;
                if !marked.remove(&id) && marked.len() < central_api::reports::MAX_BULK {
                    marked.insert(id);
                }
            }
            Act::Neighbour(id, _) => self.detail = Some(Detail::Report(id)),
            Act::AccountPanel(panel) => self.office.panel = panel,
            Act::Section(section) => {
                if self.section != section || self.detail.is_some() {
                    if self.section == Section::CentralToday
                        && matches!(section, Section::Gateways | Section::Service)
                    {
                        self.parts.remove(&section);
                        self.first_page("gateways");
                    }
                    self.turn_to(section, now);
                    return self.cleared().into_iter().collect();
                }
            }
            Act::Part(part) => {
                self.office.clear_receipt();
                self.parts.insert(self.section, part);
                self.opened = now;
                if matches!(self.section, Section::Accounts | Section::Reports) {
                    return Vec::new();
                }
                return self.cleared().into_iter().collect();
            }
            Act::Days(days) => {
                self.days = days;
                for view in self.views.values_mut() {
                    view.page = 0;
                    view.further = 0;
                }
            }
            Act::Hours(hours) => self.hours = hours,
            Act::Open(detail) => {
                self.office.panel = 0;
                self.office.clear_receipt();
                self.trail.push((self.section, self.detail.take()));
                self.section = detail.section();
                self.detail = Some(detail);
                self.opened = now;
            }
            Act::Back => {
                self.office.clear_receipt();
                let back = self.trail.pop();
                (self.section, self.detail) = back.unwrap_or((self.section, None));
            }
            Act::Sort {
                table,
                column,
                number,
            } => self.view(table).sort_by(column, number),
            Act::Page { table, to } => self.view(table).page = to,
            Act::Further(table) => self.view(table).further += 1,
            Act::Copy(table) => return self.copy(table, lang, clock, now),
            Act::Words(words) => {
                self.say(Phrase::ExportCopied.text(lang).to_owned(), Tone::Good, now);
                return vec![Effect::Copy(words)];
            }
            Act::AsTable(plot) => {
                if !self.as_tables.remove(plot) {
                    self.as_tables.insert(plot);
                }
            }
            Act::Kind(kind) => {
                self.filters.kind = kind;
                self.first_page("games");
            }
            Act::Format(format) => {
                self.filters.format = format;
                self.first_page("games");
                self.first_page("matches");
                self.first_page("wanted-cards");
            }
            Act::Day(day) => {
                self.filters.day = day;
                self.first_page("games");
            }
            Act::GamesOf(day) => {
                self.turn_to(Section::Games, now);
                self.filters = Filters {
                    day: Some(day),
                    kind: None,
                    format: None,
                    ..std::mem::take(&mut self.filters)
                };
                self.first_page("games");
                return self.cleared().into_iter().collect();
            }
            Act::List(list) => {
                self.filters.list = list;
                self.first_page("card-use");
            }
            Act::Coverage(coverage) => {
                self.filters.coverage = coverage;
                self.first_page("card-use");
            }
            Act::Waiting(which) => {
                self.filters.wanted = which;
                self.first_page("wanted-cards");
            }
            Act::PeopleOnly(only) => self.filters.people_only = only,
            Act::Seats(seats) => {
                self.filters.seats = seats;
                self.first_page("matches");
            }
            Act::Ladder(format) => self.filters.ladder = format,
            Act::Reports(state) => {
                if let Some(v) = self.office.reports.0.as_object_mut() {
                    v.remove("statuses");
                }
                self.filters.reports = state;
                self.first_page("reports");
            }
            Act::ErrorDays(days) => {
                self.filters.error_days = days;
                self.first_page("errors");
            }
            Act::Level(level) => {
                self.filters.level = level;
                self.first_page("log");
            }
            Act::Lines(text) => {
                self.turn_to(Section::Log, now);
                self.parts.insert(Section::Log, 1);
                self.filters.level = Level::default();
                self.find.clone_from(&text);
                self.sought.clone_from(&text);
                return vec![Effect::Typed(text)];
            }
            Act::Settings(settings) => self.draft = Some(settings),
            Act::Unsettled => self.draft = None,
            Act::Ask(intent) => {
                // An order on its way is not given twice.
                let sent = self.ordered.iter().find(|asked| asked.intent == intent);
                self.asked = Some(sent.cloned().unwrap_or_else(|| Asked::new(intent)));
                if self.asked.as_ref().is_some_and(Asked::at_once) {
                    let effect = self.go("", clock);
                    self.asked = None;
                    return effect.into_iter().collect();
                }
            }
            Act::Follow(game) => return vec![Effect::Follow(game)],
            Act::Retry => self.retry(),
            Act::Link(link) => return vec![Effect::Link(link)],
            Act::Choose { pick, option } => {
                if let Some(asked) = &mut self.asked {
                    asked.choose(pick, option);
                }
            }
            Act::Go if self.hand_in() => {}
            Act::Go => return self.go(text, clock).into_iter().collect(),
            Act::Cancel => self.asked = None,
        }
        Vec::new()
    }

    /// The order of the question that stands. Say with [`Desk::carried`] what
    /// came of it.
    fn go(&mut self, text: &str, clock: Clock) -> Option<Effect> {
        let asked = self.asked.as_mut().filter(|asked| !asked.sent)?;
        let deed = asked.deed(text, clock.now)?;
        asked.sent = true;
        asked.trouble = None;
        let ordered = asked.clone();
        self.ordered.push(ordered);
        Some(Effect::Do(deed))
    }

    /// What came of the oldest order on its way.
    pub fn carried(&mut self, done: Result<(), Trouble>, lang: Lang, now: f64) {
        if self.ordered.is_empty() {
            return;
        }
        let ordered = self.ordered.remove(0);
        let side = match ordered.intent.reach() {
            Reach::Central => Side::Central,
            Reach::Play | Reach::Gateway => Side::Gateway,
        };
        // Also after a refusal: it may say that this page is behind.
        self.answers.outdated(side);
        // What went out without a question gets one when it was refused.
        if done.is_err() && self.asked.is_none() && ordered.at_once() {
            self.asked = Some(ordered.clone());
        }
        let stands = self
            .asked
            .as_mut()
            .filter(|asked| asked.sent && asked.intent == ordered.intent);
        match (done, stands) {
            (Err(trouble), Some(asked))
                if trouble != Trouble::NotNow
                    && !(side == Side::Central && trouble == Trouble::Unreachable) =>
            {
                asked.sent = false;
                asked.trouble = Some(trouble);
                self.changed();
            }
            (done, stands) => {
                if stands.is_some() {
                    self.asked = None;
                }
                match done {
                    Ok(()) => {
                        if side == Side::Central {
                            self.office.selection.clear();
                        }
                        if matches!(ordered.intent, Intent::AiSettings { .. }) {
                            self.draft = None;
                        }
                        self.say(ordered.done(lang), Tone::Good, now);
                    }
                    Err(trouble) => {
                        self.say(trouble.phrase().text(lang).to_owned(), Tone::Bad, now);
                    }
                }
            }
        }
    }

    fn retry(&mut self) {
        let wanted: Vec<Wanted> = self
            .sheet(Lang::default(), Clock::default(), 0.0)
            .wants
            .into_iter()
            .collect();
        for wanted in wanted {
            self.answers.again(&wanted);
        }
    }

    fn copy(&mut self, table: &'static str, lang: Lang, clock: Clock, now: f64) -> Vec<Effect> {
        let cx = Cx::new(self, lang, clock);
        let blocks = pages::blocks(&cx).1;
        let Some(found) = blocks.iter().find_map(|block| table_of(block, table, lang)) else {
            return Vec::new();
        };
        let view = self.views.get(table).copied().unwrap_or_default();
        let asked = if found.of_chart { "" } else { &self.find };
        let (text, rows) = found.copied(view, asked);
        let said = Phrase::ManageCopied.fill_count(lang, rows, &[&rows.to_string()]);
        self.say(said, Tone::Good, now);
        vec![Effect::Copy(text)]
    }

    /// The page in words.
    #[must_use]
    pub fn sheet(&self, lang: Lang, clock: Clock, now: f64) -> Sheet {
        let cx = Cx::new(self, lang, clock);
        let (controls, blocks) = pages::blocks(&cx);
        let mut blocks: Vec<_> = blocks
            .into_iter()
            .map(|block| self.arranged(block, lang))
            .collect();
        self.office.show(&mut blocks, lang);
        if blocks.is_empty() {
            blocks.push(Block::State(State::Empty(
                Phrase::ManageNothingYet.text(lang).to_owned(),
            )));
        }
        if self.older && self.section.side() == Side::Gateway {
            blocks.push(Block::Note(
                Phrase::ManageVersionUnavailable.text(lang).to_owned(),
                Tone::Quiet,
            ));
        }
        if self.section == Section::Reports {
            pages::reports::request_previews(&cx, &blocks);
        }
        let wants = cx.wants.into_inner();
        let (mut oldest, mut trouble) = (None::<f64>, None);
        for slot in wants.iter().filter_map(|wanted| self.answers.of(wanted)) {
            let Some(came) = slot.came() else { continue };
            oldest = Some(oldest.map_or(came, |old| old.min(came)));
            if let Some(why) = slot.trouble() {
                trouble = Some((why, came));
            }
        }
        let stale = trouble.map(|(why, came)| {
            let ago = say::duration(lang, (now - came).max(0.0) as u64);
            format!(
                "{} {}",
                why.phrase().text(lang),
                Phrase::ManageAsOf.fill(lang, &[&ago])
            )
        });
        Sheet {
            section: self.section,
            controls,
            blocks,
            as_of: oldest.map(|came| clock.now - (now - came).max(0.0) as i64),
            stale,
            wants,
        }
    }

    fn arranged(&self, block: Block, lang: Lang) -> Block {
        let view = |id| self.views.get(id).copied().unwrap_or_default();
        match block {
            Block::Table(table) => {
                let view = view(table.id);
                Block::Table(table.arranged(view, &self.find))
            }
            Block::Plot(plot) if self.as_tables.contains(plot.id) => {
                // What is searched for is no value of a chart.
                Block::Table(plot.table(lang).arranged(view(plot.id), ""))
            }
            Block::Halves(a, b) => Block::Halves(
                Box::new(self.arranged(*a, lang)),
                Box::new(self.arranged(*b, lang)),
            ),
            other => other,
        }
    }

    /// How a table is turned and sorted.
    #[must_use]
    pub fn view_of(&self, table: &str) -> View {
        self.views.get(table).copied().unwrap_or_default()
    }
}

/// The table `id` in `block`, a chart's too.
fn table_of(block: &Block, id: &str, lang: Lang) -> Option<sheet::Table> {
    match block {
        Block::Table(table) if table.id == id => Some(table.clone()),
        Block::Plot(plot) if plot.id == id => Some(plot.table(lang)),
        Block::Halves(a, b) => table_of(a, id, lang).or_else(|| table_of(b, id, lang)),
        _ => None,
    }
}

/// What a page is said from.
struct Cx<'a> {
    desk: &'a Desk,
    lang: Lang,
    clock: Clock,
    wants: RefCell<Vec<Wanted>>,
}

impl<'a> Cx<'a> {
    fn new(desk: &'a Desk, lang: Lang, clock: Clock) -> Self {
        Self {
            desk,
            lang,
            clock,
            wants: RefCell::default(),
        }
    }

    fn text(&self, phrase: Phrase) -> String {
        phrase.text(self.lang).to_owned()
    }

    fn wants(&self, wanted: &Wanted) {
        let mut wants = self.wants.borrow_mut();
        if !wants.contains(wanted) {
            wants.push(wanted.clone());
        }
    }

    /// The answer to `wanted`, if there is one.
    fn know(&self, wanted: &Wanted) -> Option<&'a Answered> {
        self.wants(wanted);
        self.desk.answers.of(wanted)?.answer()
    }

    /// The answer to `wanted`, or what to show in its place.
    fn get(&self, wanted: &Wanted) -> Result<&'a Answered, State> {
        self.wants(wanted);
        let slot = self.desk.answers.of(wanted);
        if let Some(answer) = slot.and_then(|slot| slot.answer()) {
            return Ok(answer);
        }
        Err(match slot.and_then(Slot::trouble) {
            None => State::Loading,
            Some(Trouble::Missing) if wanted.side() == Side::Gateway => {
                State::Refused(self.text(Phrase::ManageVersionUnavailable), false)
            }
            Some(trouble) => State::Refused(
                self.text(trouble.phrase()),
                !matches!(
                    trouble,
                    // It comes by itself, or not at all.
                    Trouble::Counting
                        | Trouble::StillPlayed
                        | Trouble::Missing
                        | Trouble::RightEnded
                        | Trouble::WhileRanked
                ),
            ),
        })
    }

    /// Whether what `question` asks for is told once a game is over.
    fn still_played(&self, question: Question) -> bool {
        let slot = self.desk.answers.of(&Wanted::Gateway(question));
        slot.and_then(Slot::trouble) == Some(Trouble::StillPlayed)
    }

    fn at_gateway(&self, question: Question) -> Result<&'a Answered, State> {
        self.get(&Wanted::Gateway(question))
    }

    fn at_central(&self, question: AtCentral) -> Result<&'a Answered, State> {
        self.get(&Wanted::Central(question))
    }

    /// The part of the section in front.
    fn part(&self) -> u8 {
        self.desk
            .parts
            .get(&self.desk.section)
            .copied()
            .unwrap_or(0)
    }

    /// How many pages of its server's a table wants.
    fn further(&self, table: &str) -> usize {
        self.desk.view_of(table).further
    }

    fn days(&self) -> Control {
        Control::Choice {
            label: None,
            options: PERIODS
                .into_iter()
                .map(|days| {
                    (
                        Phrase::ManagePeriod.fill_count(
                            self.lang,
                            usize::from(days),
                            &[&days.to_string()],
                        ),
                        Act::Days(days),
                        self.desk.days == days,
                    )
                })
                .collect(),
        }
    }

    /// The hours the server is shown for: no more than a day at a gateway that
    /// did not say that it has more.
    fn hours(&self) -> u16 {
        if self.desk.answers.keeps_measurements() {
            self.desk.hours
        } else {
            self.desk.hours.min(HOURS_IN_MEMORY)
        }
    }

    fn choice_of_hours(&self) -> Control {
        let shown = self.hours();
        let keeps = self.desk.answers.keeps_measurements();
        Control::Choice {
            label: None,
            options: HOURS
                .into_iter()
                .filter(|hours| keeps || *hours <= HOURS_IN_MEMORY)
                .map(|hours| {
                    let (phrase, count) = if hours > HOURS_IN_MEMORY {
                        (Phrase::ManagePeriod, usize::from(hours / 24))
                    } else {
                        (Phrase::ManageHours, usize::from(hours))
                    };
                    (
                        phrase.fill_count(self.lang, count, &[&count.to_string()]),
                        Act::Hours(hours),
                        shown == hours,
                    )
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests;
