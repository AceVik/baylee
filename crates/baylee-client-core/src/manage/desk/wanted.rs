//! What a page wants to know, whom it asks, what came back and how old that is.
//!
//! A page asks by naming the answer it shows ([`Wanted`]); what it named last is
//! asked for while it stands, and nothing else. Every answer of an
//! administrator's lies in one place ([`Answers`]), so that all of it goes at
//! once when the right does.

use central_api::admin::client::Ask;
use central_api::admin::games::{GameFilter, GameSeats, LATEST};
use central_api::ranked::Format;
use central_api::reports::{ReportFilter, ReportSort};
use serde::de::DeserializeOwned;

use super::section::Side;
use crate::i18n::Phrase;
use crate::manage::asks::Question;
use crate::manage::central::{Answer, Id, ReportState, Seated};
use crate::manage::{
    Live, Metrics, Overview, ai_results, balance, card_use, cards, connections, database, games,
    log, machine, modes, notices, ordered, play_times, players, server, settings, statistics,
    tables, today, wanted_cards,
};

const DAY: i64 = 86_400;
/// How many reports are asked for at once.
pub const REPORTS_A_PAGE: u32 = 50;
/// How far back the ranked games are listed.
const GAMES_BACK: i64 = central_api::admin::games::MAX_PERIOD_DAYS - 1;

/// What is asked of Central by one of its administrators.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AtCentral {
    /// Its counts.
    Overview,
    /// Its statistics, of so many days.
    Statistics(u16),
    /// Where people sign in from.
    Countries,
    /// Finished ranked games.
    Games {
        /// Of this format alone.
        format: Option<String>,
        /// Who sat there.
        seats: Seats,
        /// The `next` of the page before.
        before: Option<Id>,
    },
    /// Who sits in ranked games, by their ids at the gateway.
    Seated(Vec<Id>),
    /// Accounts.
    Accounts {
        /// Part of a name, or `#` and a tag.
        text: String,
        /// The last of the page before.
        before: Option<Id>,
    },
    /// One of them.
    Account(Id),
    /// Its ranked games.
    AccountGames {
        /// Whose.
        account: Id,
        /// The `next` of the page before.
        before: Option<Id>,
    },
    /// The AI players.
    AiPlayers,
    /// Their settings.
    AiSettings,
    /// The seasons and the tasks' calendar.
    Seasons,
    /// Bug reports.
    Reports {
        /// In this state alone.
        state: Option<ReportState>,
        /// With these words.
        text: String,
        /// How many to skip.
        offset: u32,
    },
    /// One of them.
    Report(Id),
    /// Registered gateways.
    Gateways {
        /// The last of the page before.
        before: Option<Id>,
    },
    /// The audit.
    Audit {
        /// About this account alone.
        account: Option<Id>,
        /// The last of the page before.
        before: Option<Id>,
    },
    /// The ladder, of so many days.
    Ladder(u16),
    /// The AI players' results.
    AiResults(u16),
    /// The tasks and the Tower.
    Challenges(u16),
    /// The chat.
    ChatHealth(u16),
    /// A named read from the extended native contract.
    Read(super::office::Read),
    /// A complete bounded download. Offset zero starts the stream.
    File(Id, bool),
}

/// Who sat in a ranked game, for the filter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seats {
    /// Anybody.
    #[default]
    Everyone,
    /// People alone.
    People,
    /// A person and an AI player.
    Mixed,
    /// AI players alone.
    Ai,
}

impl AtCentral {
    /// The question as Central takes it, at `now` in Unix seconds. None where
    /// it is none Central would answer.
    #[must_use]
    pub fn ask(&self, now: i64) -> Option<Ask> {
        let ask = match self {
            Self::Overview => Ask::Overview {},
            Self::Statistics(days) => Ask::Statistics { days: *days },
            Self::Countries => Ask::Countries {},
            Self::Games {
                format,
                seats,
                before,
            } => Ask::Games {
                filter: GameFilter {
                    format: match format {
                        Some(format) => Some(format.parse::<Format>().ok()?),
                        None => None,
                    },
                    seats: match seats {
                        Seats::Everyone => GameSeats::Everyone,
                        Seats::People => GameSeats::People,
                        Seats::Mixed => GameSeats::Mixed,
                        Seats::Ai => GameSeats::Ai,
                    },
                    from: ((now.div_euclid(DAY) - GAMES_BACK) * DAY).max(0),
                    until: ((now.div_euclid(DAY) + 1) * DAY).min(LATEST),
                },
                before: *before,
            },
            Self::Seated(games) => Ask::Seated {
                games: games.clone(),
            },
            Self::Accounts { text, before } => Ask::Accounts {
                query: Some(text.trim().to_owned()).filter(|text| !text.is_empty()),
                before: *before,
            },
            Self::Account(account) => Ask::Account { account: *account },
            Self::AccountGames { account, before } => Ask::AccountGames {
                account: *account,
                before: *before,
            },
            Self::AiPlayers => Ask::AiPlayers {},
            Self::AiSettings => Ask::AiSettings {},
            Self::Seasons => Ask::Seasons {},
            Self::Reports {
                state,
                text,
                offset,
            } => Ask::Reports {
                filter: Box::new(ReportFilter {
                    statuses: state.and_then(ReportState::status).into_iter().collect(),
                    q: Some(text.trim().to_owned()).filter(|text| !text.is_empty()),
                    ..ReportFilter::default()
                }),
                sort: ReportSort::Received,
                descending: true,
                offset: *offset,
                limit: REPORTS_A_PAGE,
            },
            Self::Report(report) => Ask::Report { report: *report },
            Self::Gateways { before } => Ask::Gateways {
                state: None,
                before: *before,
            },
            Self::Audit { account, before } => Ask::Audit {
                account: *account,
                before: *before,
            },
            Self::Ladder(days) => Ask::Ladder { days: *days },
            Self::AiResults(days) => Ask::AiResults { days: *days },
            Self::Challenges(days) => Ask::Challenges { days: *days },
            Self::ChatHealth(days) => Ask::ChatHealth { days: *days },
            Self::Read(read) => read.ask()?,
            Self::File(report, record) => Ask::Attachment {
                report: *report,
                part: if *record {
                    central_api::reports::Part::Record
                } else {
                    central_api::reports::Part::Client
                },
                offset: 0,
            },
        };
        ask.valid().then_some(ask)
    }

    /// Read only the answer expected by this part of the desk.
    /// # Errors
    /// A different or unknown answer belongs to no part of this page.
    pub fn read(&self, value: serde_json::Value) -> Result<Answered, Trouble> {
        if let Self::Read(read) = self {
            return read.answer(value);
        }
        let answer = Answer::read(value).map_err(|_| Trouble::Unfit)?;
        if matches!(answer, Answer::Unknown) {
            return Err(Trouble::Missing);
        }
        Ok(Answered::Central(Box::new(answer)))
    }
}

/// An answer a page wants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// The gateway's counts.
    Overview,
    /// Who is here and which tables are open.
    Live,
    /// What the machine measured since the last answer.
    Metrics,
    /// What the listed gateways say of themselves.
    Directory,
    /// Another question at the gateway.
    Gateway(Question),
    /// A question at Central.
    Central(AtCentral),
}

impl Wanted {
    /// Whether it is a sum over a period, which a gateway may count for longer
    /// than anything else is waited for.
    #[must_use]
    pub const fn is_a_sum(&self) -> bool {
        matches!(
            self,
            Self::Gateway(
                Question::Statistics { .. }
                    | Question::CardUse { .. }
                    | Question::WantedCards { .. }
                    | Question::Balance { .. }
                    | Question::People { .. }
                    | Question::Connections { .. }
                    | Question::AiResults { .. }
                    | Question::Modes { .. }
            )
        )
    }

    /// Whether it is what happens now, which a page asks for every few seconds.
    #[must_use]
    pub const fn is_of_this_moment(&self) -> bool {
        matches!(
            self,
            Self::Live | Self::Metrics | Self::Gateway(Question::Tables)
        )
    }

    /// Whose right it needs. The directory is anybody's to read, and shown to
    /// Central's administrators.
    #[must_use]
    pub const fn side(&self) -> Side {
        match self {
            Self::Overview | Self::Live | Self::Metrics | Self::Gateway(_) => Side::Gateway,
            Self::Directory | Self::Central(_) => Side::Central,
        }
    }

    /// How often it is asked for while a page shows it, in seconds.
    fn every(&self) -> f64 {
        match self {
            _ if self.is_of_this_moment() => 5.0,
            Self::Central(AtCentral::Read(read)) if read.poll() => 5.0,
            Self::Gateway(Question::Machine | Question::Today { .. } | Question::Log { .. }) => {
                10.0
            }
            Self::Overview => 30.0,
            // A task that runs ends by itself, and so does a maintenance.
            Self::Gateway(Question::Settings) => 15.0,
            Self::Directory
            | Self::Gateway(
                Question::Announcements
                | Question::Server { .. }
                | Question::Database
                | Question::Errors { .. }
                | Question::Orders { .. },
            )
            | Self::Central(AtCentral::Overview | AtCentral::AiPlayers) => 60.0,
            // Counted at most once a minute, and a long answer besides.
            _ => 300.0,
        }
    }
}

/// A gateway of the directory with its own counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// Its address.
    pub origin: String,
    /// What its operator calls it.
    pub name: String,
    /// The build it reported.
    pub version: String,
    /// Whether Central heard from it just now.
    pub online: bool,
    /// Its people, tables and games, where it reports them.
    pub counts: Option<(u32, u32, u32)>,
}

/// What came back.
#[derive(Clone, Debug)]
pub enum Answered {
    /// Decoded on the Central thread.
    File(super::attachment::File),
    /// An extended Central read. No credentials enter this cache.
    Read(super::office::Private),
    /// [`Wanted::Overview`].
    Overview(Box<Overview>),
    /// [`Wanted::Live`].
    Live(Box<Live>),
    /// [`Wanted::Metrics`].
    Metrics(Box<Metrics>),
    /// [`Wanted::Directory`].
    Directory(Vec<Listed>),
    /// [`Question::Statistics`].
    Statistics(Box<statistics::Statistics>),
    /// [`Question::CardUse`].
    CardUse(Box<card_use::CardUse>),
    /// [`Question::WantedCards`].
    WantedCards(Box<wanted_cards::WantedCards>),
    /// [`Question::Balance`].
    Balance(Box<balance::Balance>),
    /// [`Question::People`].
    People(Box<play_times::People>),
    /// [`Question::Connections`].
    Connections(Box<connections::Connections>),
    /// [`Question::AiResults`].
    AiResults(Box<ai_results::AiResults>),
    /// [`Question::Modes`].
    Modes(Box<modes::Modes>),
    /// [`Question::Games`].
    Games(games::GamePage),
    /// [`Question::Players`].
    Players(players::PlayerPage),
    /// [`Question::GameDecks`].
    GameDecks(games::GameDecks),
    /// [`Question::Player`].
    Person(Box<players::Person>),
    /// [`Question::PlayerDecks`].
    PlayerDecks(players::Decks),
    /// [`Question::Cards`].
    Cards(cards::CardPage),
    /// [`Question::Blocks`].
    Blocks(cards::BlockPage),
    /// [`Question::Sets`].
    Sets(cards::Sets),
    /// [`Question::Set`].
    Set(cards::SetCards),
    /// [`Question::Announcements`].
    Announcements(notices::Announcements),
    /// [`Question::Tables`].
    Tables(tables::Tables),
    /// [`Question::Server`].
    Server(Box<server::Server>),
    /// [`Question::Machine`].
    Machine(Box<machine::Machine>),
    /// [`Question::Database`].
    Database(Box<database::Database>),
    /// [`Question::Today`].
    Today(Box<today::Today>),
    /// [`Question::Log`].
    Log(log::Log),
    /// [`Question::Errors`].
    Errors(log::Errors),
    /// [`Question::Settings`].
    Settings(Box<settings::Settings>),
    /// [`Question::Orders`].
    Orders(ordered::Orders),
    /// Central's.
    Central(Box<Answer>),
}

fn read<T: DeserializeOwned>(answer: &[u8]) -> Option<T> {
    serde_json::from_slice(answer).ok()
}

impl Question {
    /// The gateway's answer to it. None where it is none.
    #[must_use]
    pub fn answered(&self, answer: &[u8]) -> Option<Answered> {
        Some(match self {
            Self::Statistics { .. } => Answered::Statistics(read(answer)?),
            Self::CardUse { .. } => Answered::CardUse(read(answer)?),
            Self::WantedCards { .. } => Answered::WantedCards(read(answer)?),
            Self::Balance { .. } => Answered::Balance(read(answer)?),
            Self::People { .. } => Answered::People(read(answer)?),
            Self::Connections { .. } => Answered::Connections(read(answer)?),
            Self::AiResults { .. } => Answered::AiResults(read(answer)?),
            Self::Modes { .. } => Answered::Modes(read(answer)?),
            Self::Games(_) => Answered::Games(read(answer)?),
            Self::Players { .. } => Answered::Players(read(answer)?),
            Self::GameDecks { .. } => Answered::GameDecks(read(answer)?),
            Self::Player { .. } => Answered::Person(read(answer)?),
            Self::PlayerDecks { .. } => Answered::PlayerDecks(read(answer)?),
            Self::Cards { .. } => Answered::Cards(read(answer)?),
            Self::Blocks { .. } => Answered::Blocks(read(answer)?),
            Self::Sets => Answered::Sets(read(answer)?),
            Self::Set { .. } => Answered::Set(read(answer)?),
            Self::Announcements => Answered::Announcements(read(answer)?),
            Self::Tables => Answered::Tables(read(answer)?),
            Self::Server { .. } => Answered::Server(read(answer)?),
            Self::Machine => Answered::Machine(read(answer)?),
            Self::Database => Answered::Database(read(answer)?),
            Self::Today { .. } => Answered::Today(read(answer)?),
            Self::Log { .. } => Answered::Log(read(answer)?),
            Self::Errors { .. } => Answered::Errors(read(answer)?),
            Self::Settings => Answered::Settings(read(answer)?),
            Self::Orders { .. } => Answered::Orders(read(answer)?),
        })
    }
}

/// Why something was not answered or not done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The right over this gateway is over.
    RightEnded,
    /// Central gives nobody administration who plays a ranked match.
    WhileRanked,
    /// The budget of requests is spent.
    Busy,
    /// Central did not vouch for this order.
    Refused,
    /// The thing is no longer as the order took it: a game over, a ban lifted.
    NotNow,
    /// The game is still being played, and its decks are read once it is over.
    StillPlayed,
    /// No place left to follow a game.
    Full,
    /// The server is still counting what was asked for.
    Counting,
    /// The server is there and could not answer.
    Failed,
    /// No answer.
    Unreachable,
    /// The server is from before the question, or the account is none of its
    /// administrators: there is nothing to show.
    Missing,
    /// The server does not take the words or the moment.
    Unfit,
    /// Central wants the password first.
    Password,
    /// A field failed the contract check.
    Invalid,
}

impl Trouble {
    /// Whether nothing the right over the gateway let one read may be shown any
    /// longer.
    #[must_use]
    pub const fn ends(self) -> bool {
        matches!(self, Self::RightEnded | Self::WhileRanked)
    }

    /// How soon after it the same is asked for again, in seconds.
    const fn again(self) -> f64 {
        match self {
            // A server from before the question learns it with its next version,
            // whichever way it says that it does not know it.
            Self::Missing | Self::Unfit => 600.0,
            Self::StillPlayed => 60.0,
            _ => AGAIN,
        }
    }

    /// What it says.
    #[must_use]
    pub const fn phrase(self) -> Phrase {
        match self {
            Self::Invalid => Phrase::CentralInvalid,
            Self::RightEnded => Phrase::ManageRightEnded,
            Self::WhileRanked => Phrase::ManageWhileRanked,
            Self::Busy => Phrase::ManageBusy,
            Self::Refused => Phrase::ManageRefused,
            Self::NotNow => Phrase::ManageNotNow,
            Self::StillPlayed => Phrase::ManageStillPlayed,
            Self::Full => Phrase::ManageFull,
            Self::Counting => Phrase::ManageCounting,
            Self::Failed => Phrase::ManageFailed,
            Self::Unreachable => Phrase::GatewayUnreachable,
            Self::Missing => Phrase::ManageMissing,
            Self::Unfit => Phrase::ManageUnfit,
            Self::Password => Phrase::ManagePasswordFirst,
        }
    }
}

/// Before every moment: nothing is waited for.
const AT_ONCE: f64 = f64::NEG_INFINITY;
/// How soon after a failure something is asked for again, in seconds.
const AGAIN: f64 = 5.0;
/// How soon Central is asked again who plays a ranked game, once it said that it
/// names nobody.
const KEPT_BACK: f64 = 600.0;
/// An answer younger than this is shown again without asking.
const YOUNG: f64 = 60.0;
/// How many answers are kept.
const KEPT: usize = 80;

/// What is known of one wanted answer.
#[derive(Clone, Debug)]
pub struct Slot {
    wanted: Wanted,
    /// The last answer.
    answer: Option<Answered>,
    /// When it came, in the page's seconds.
    came: Option<f64>,
    /// Another is on its way.
    asked: bool,
    /// An order was given since, which may have changed it.
    outdated: bool,
    /// Not before then.
    not_before: f64,
    /// Why none came since.
    trouble: Option<Trouble>,
    /// When a page last wanted it.
    used: f64,
}

impl Slot {
    /// The answer.
    #[must_use]
    pub fn answer(&self) -> Option<&Answered> {
        self.answer.as_ref()
    }

    /// When it came.
    #[must_use]
    pub const fn came(&self) -> Option<f64> {
        self.came
    }

    /// Why none came since.
    #[must_use]
    pub const fn trouble(&self) -> Option<Trouble> {
        self.trouble
    }

    /// Whether another is on its way.
    #[must_use]
    pub const fn asked(&self) -> bool {
        self.asked
    }
}

/// Every answer an administrator was given.
#[derive(Clone, Debug, Default)]
pub struct Answers {
    slots: Vec<Slot>,
}

impl Answers {
    pub(super) fn finish(&mut self, wanted: &Wanted) {
        self.slots.retain(|slot| slot.wanted != *wanted);
    }
    /// What is known of `wanted`.
    #[must_use]
    pub fn of(&self, wanted: &Wanted) -> Option<&Slot> {
        self.slots.iter().find(|slot| slot.wanted == *wanted)
    }

    /// Whether the gateway keeps what it measured for more than a day.
    pub(super) fn keeps_measurements(&self) -> bool {
        self.slots.iter().any(|slot| match slot.answer() {
            Some(Answered::Server(server)) => server.kept_since.is_some(),
            _ => false,
        })
    }

    /// Who sits in the ranked `game`, from whichever answer names it.
    #[must_use]
    pub fn seated(&self, game: Id) -> Option<&Seated> {
        self.slots.iter().find_map(|slot| match slot.answer()? {
            Answered::Central(answer) => match &**answer {
                Answer::Seated { games, .. } => games.iter().find(|seated| seated.game == game),
                _ => None,
            },
            _ => None,
        })
    }

    /// Whether Central's operator keeps from its administrators who sits in a
    /// ranked game: it said so, and has named nobody since.
    pub(super) fn seated_kept_back(&self) -> bool {
        let mut kept_back = false;
        for slot in &self.slots {
            if let Some(Answered::Central(answer)) = slot.answer()
                && let Answer::Seated {
                    games,
                    switched_off,
                } = &**answer
            {
                if !games.is_empty() {
                    return false;
                }
                kept_back |= switched_off;
            }
        }
        kept_back
    }

    fn slot(&mut self, wanted: &Wanted) -> &mut Slot {
        let at = self
            .slots
            .iter()
            .position(|slot| slot.wanted == *wanted)
            .unwrap_or_else(|| {
                self.slots.push(Slot {
                    wanted: wanted.clone(),
                    answer: None,
                    came: None,
                    asked: false,
                    outdated: false,
                    not_before: AT_ONCE,
                    trouble: None,
                    used: 0.0,
                });
                self.slots.len() - 1
            });
        &mut self.slots[at]
    }

    /// Whether `wanted` is to be asked for at `now`, for a page that was opened
    /// at `opened`. Say with [`Answers::sent`] that it was.
    pub fn due(&mut self, wanted: &Wanted, now: f64, opened: f64) -> bool {
        let every = wanted.every();
        let settled = self.names_nobody(wanted, now);
        let slot = self.slot(wanted);
        slot.used = now;
        if settled || slot.asked || now < slot.not_before {
            return false;
        }
        slot.trouble.is_some()
            || slot.outdated
            || slot
                .came
                .is_none_or(|came| now >= came + every || came < opened - YOUNG)
    }

    /// Whether `wanted` asks who plays some ranked games and Central just said for
    /// others that it tells nobody, or that it does not know the question: each
    /// page shows other games, and none of them is asked for to hear it again.
    fn names_nobody(&self, wanted: &Wanted, now: f64) -> bool {
        let of_seats = |wanted: &Wanted| matches!(wanted, Wanted::Central(AtCentral::Seated(_)));
        of_seats(wanted)
            && self.slots.iter().any(|slot| {
                let unknown = slot.trouble == Some(Trouble::Missing) && now < slot.not_before;
                let kept_back = || {
                    slot.came.is_some_and(|came| now < came + KEPT_BACK)
                        && !slot.outdated
                        && matches!(&slot.answer, Some(Answered::Central(answer))
                            if matches!(**answer, Answer::Seated { switched_off: true, .. }))
                };
                of_seats(&slot.wanted) && (unknown || kept_back())
            })
    }

    /// `wanted` was asked for.
    pub fn sent(&mut self, wanted: &Wanted) {
        let slot = self.slot(wanted);
        slot.asked = true;
        slot.outdated = false;
    }

    /// What came of asking for `wanted`.
    pub fn take(&mut self, wanted: &Wanted, now: f64, answer: Result<Answered, Trouble>) {
        let slot = self.slot(wanted);
        // An order given while it was on its way leaves it outdated: it may be
        // from before that.
        slot.asked = false;
        match answer {
            Ok(answer) => {
                slot.answer = Some(answer);
                slot.came = Some(now);
                slot.trouble = None;
                slot.not_before = AT_ONCE;
            }
            Err(trouble) => {
                slot.trouble = Some(trouble);
                slot.not_before = now + trouble.again();
                if trouble == Trouble::Missing {
                    slot.answer = None;
                    slot.came = None;
                }
            }
        }
        self.forget();
    }

    /// Everything of `side` is asked for again as soon as a page shows it: an
    /// order may have changed any of it.
    pub fn outdated(&mut self, side: Side) {
        for slot in &mut self.slots {
            if slot.wanted.side() == side {
                slot.outdated = true;
                slot.not_before = AT_ONCE;
            }
        }
    }

    /// `wanted` may be asked for again at once.
    pub fn again(&mut self, wanted: &Wanted) {
        self.slot(wanted).not_before = AT_ONCE;
    }

    /// A manual refresh keeps in-flight reads and the server's retry delay.
    pub(super) fn refresh(&mut self, wanted: &Wanted) {
        let slot = self.slot(wanted);
        if !slot.asked {
            slot.outdated = true;
        }
    }

    /// Nothing of `side` is known any longer, for `trouble`. All of it waits
    /// before it is asked for again: the answers that say so would otherwise
    /// end one another, and each be asked for at once.
    pub fn end(&mut self, side: Side, trouble: Trouble, now: f64) {
        for slot in &mut self.slots {
            if slot.wanted.side() == side {
                slot.answer = None;
                slot.came = None;
                slot.outdated = false;
                slot.trouble = Some(trouble);
                slot.not_before = now + AGAIN;
            }
        }
    }

    /// The answers nobody looked at for the longest go first.
    fn forget(&mut self) {
        while self.slots.len() > KEPT {
            let oldest = self
                .slots
                .iter()
                .enumerate()
                .filter(|(_, slot)| !slot.asked)
                .min_by(|(_, a), (_, b)| a.used.total_cmp(&b.used))
                .map(|(at, _)| at);
            let Some(oldest) = oldest else { return };
            self.slots.swap_remove(oldest);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::made_up;

    fn live() -> Answered {
        Answered::Live(Box::default())
    }

    #[test]
    fn an_answer_is_asked_for_while_it_is_shown_and_not_every_moment() {
        let mut answers = Answers::default();
        assert!(answers.due(&Wanted::Live, 10.0, 10.0));
        answers.sent(&Wanted::Live);
        assert!(!answers.due(&Wanted::Live, 20.0, 10.0), "it is on its way");
        answers.take(&Wanted::Live, 21.0, Ok(live()));
        assert!(!answers.due(&Wanted::Live, 24.0, 10.0));
        assert!(answers.due(&Wanted::Live, 26.0, 10.0));
        let long = Wanted::Gateway(Question::Statistics { days: 30 });
        answers.sent(&long);
        answers.take(&long, 30.0, Ok(live()));
        assert!(!answers.due(&long, 200.0, 10.0));
        assert!(answers.due(&long, 200.0, 199.0), "a page opened anew asks");
        assert!(!answers.due(&long, 60.0, 59.0), "but not for a young one");
    }

    #[test]
    fn manual_refresh_respects_reads_in_progress_and_retry_delays() {
        let mut answers = Answers::default();
        answers.take(&Wanted::Live, 1.0, Ok(live()));
        assert!(!answers.due(&Wanted::Live, 1.1, 0.0));
        answers.refresh(&Wanted::Live);
        assert!(answers.due(&Wanted::Live, 1.1, 0.0));
        answers.sent(&Wanted::Live);
        answers.refresh(&Wanted::Live);
        assert!(!answers.due(&Wanted::Live, 1.2, 0.0));
        answers.take(&Wanted::Live, 1.3, Ok(live()));
        assert!(!answers.due(&Wanted::Live, 1.4, 0.0));
        answers.take(&Wanted::Live, 1.5, Err(Trouble::Unreachable));
        answers.refresh(&Wanted::Live);
        assert!(!answers.due(&Wanted::Live, 1.6, 0.0));
    }

    #[test]
    fn a_failure_keeps_the_answer_and_waits() {
        let mut answers = Answers::default();
        answers.take(&Wanted::Live, 1.0, Ok(live()));
        answers.take(&Wanted::Live, 9.0, Err(Trouble::Unreachable));
        let slot = answers.of(&Wanted::Live).expect("known");
        assert!(slot.answer().is_some());
        assert_eq!(slot.came(), Some(1.0), "what is shown is that old");
        assert!(!answers.due(&Wanted::Live, 12.0, 0.0));
        assert!(answers.due(&Wanted::Live, 14.0, 0.0));
    }

    #[test]
    fn what_a_server_does_not_have_is_not_asked_for_again_and_again() {
        let mut answers = Answers::default();
        let wanted = Wanted::Central(AtCentral::Overview);
        answers.take(&wanted, 1.0, Ok(live()));
        answers.take(&wanted, 9.0, Err(Trouble::Missing));
        assert!(answers.of(&wanted).expect("known").answer().is_none());
        assert!(!answers.due(&wanted, 500.0, 499.0));
        assert!(answers.due(&wanted, 620.0, 499.0));
    }

    /// Each page shows other ranked games. A Central that names nobody, or is from
    /// before the question, is not asked about each of them.
    #[test]
    fn a_central_that_names_nobody_is_not_asked_for_every_game() {
        let of = |game: u8| Wanted::Central(AtCentral::Seated(vec![[game; 16]]));
        let nobody = |switched_off| {
            Answered::Central(Box::new(Answer::Seated {
                games: Vec::new(),
                switched_off,
            }))
        };
        for (answer, again) in [
            (Err(Trouble::Missing), false),
            (Ok(nobody(true)), false),
            (Ok(nobody(false)), true),
            (Err(Trouble::Unreachable), true),
        ] {
            let mut answers = Answers::default();
            assert!(answers.due(&of(1), 10.0, 10.0));
            answers.sent(&of(1));
            answers.take(&of(1), 11.0, answer.clone());
            assert_eq!(answers.due(&of(2), 12.0, 10.0), again, "{answer:?}");
            assert_eq!(answers.due(&of(2), 600.0, 10.0), again, "{answer:?}");
            assert!(answers.due(&of(2), 612.0, 10.0), "{answer:?}");
            assert!(answers.due(&Wanted::Live, 12.0, 10.0));
        }
        let mut answers = Answers::default();
        answers.take(&of(1), 11.0, Err(Trouble::Missing));
        answers.outdated(Side::Central);
        assert!(
            answers.due(&of(2), 12.0, 10.0),
            "an order asks for all anew"
        );
    }

    /// Whatever a server from before a question answers, it is asked again after
    /// ten minutes; a game's decks once a minute until it is over.
    #[test]
    fn a_question_that_is_not_known_or_not_yet_answered_waits() {
        for (trouble, waits) in [
            (Trouble::Missing, 600.0),
            (Trouble::Unfit, 600.0),
            (Trouble::StillPlayed, 60.0),
            (Trouble::Unreachable, 5.0),
        ] {
            let mut answers = Answers::default();
            let decks = Wanted::Gateway(Question::GameDecks { game: "g".into() });
            answers.take(&decks, 1.0, Err(trouble));
            assert!(!answers.due(&decks, waits, 0.0), "{trouble:?}");
            assert!(answers.due(&decks, 2.0 + waits, 0.0), "{trouble:?}");
        }
    }

    #[test]
    fn a_right_that_ends_takes_its_answers_and_leaves_the_others() {
        let mut answers = Answers::default();
        let central = Wanted::Central(AtCentral::Overview);
        answers.take(&Wanted::Live, 1.0, Ok(live()));
        answers.take(&central, 1.0, Ok(live()));
        answers.end(Side::Gateway, Trouble::RightEnded, 0.0);
        let live = answers.of(&Wanted::Live).expect("it says why");
        assert!(live.answer().is_none() && live.came().is_none());
        assert_eq!(live.trouble(), Some(Trouble::RightEnded));
        assert!(!answers.due(&Wanted::Live, 1.0, 0.0));
        assert!(answers.of(&central).is_some());
        answers.outdated(Side::Central);
        assert!(answers.due(&central, 2.0, 0.0));
    }

    #[test]
    fn only_so_many_answers_are_kept() {
        let mut answers = Answers::default();
        for offset in 0..200 {
            let wanted = Wanted::Gateway(Question::Blocks { offset });
            answers.due(&wanted, f64::from(offset), 0.0);
            answers.take(&wanted, f64::from(offset), Ok(live()));
        }
        assert_eq!(answers.slots.len(), KEPT);
        assert!(
            answers
                .of(&Wanted::Gateway(Question::Blocks { offset: 199 }))
                .is_some()
        );
    }

    #[test]
    fn central_takes_every_question_of_a_page() {
        const NOW: i64 = 1_798_137_000;
        let id = [7; 16];
        let games = |format: Option<&str>| AtCentral::Games {
            format: format.map(str::to_owned),
            seats: Seats::Mixed,
            before: Some(id),
        };
        for asked in [
            AtCentral::Overview,
            AtCentral::Statistics(180),
            AtCentral::Countries,
            games(None),
            games(Some("commander")),
            AtCentral::Accounts {
                text: "Mic".into(),
                before: None,
            },
            AtCentral::Accounts {
                text: " ".into(),
                before: Some(id),
            },
            AtCentral::Account(id),
            AtCentral::AiPlayers,
            AtCentral::AiSettings,
            AtCentral::Reports {
                state: Some(ReportState::New),
                text: "countdown".into(),
                offset: 50,
            },
            AtCentral::Report(id),
            AtCentral::Gateways { before: None },
            AtCentral::Audit {
                account: None,
                before: None,
            },
        ] {
            assert!(asked.ask(NOW).is_some(), "{asked:?}");
        }
        assert!(games(Some("chess")).ask(NOW).is_none());
    }

    #[test]
    fn a_gateway_answer_is_read_by_its_question() {
        let answer = Question::Statistics { days: 30 }.answered(made_up::STATISTICS.as_bytes());
        assert!(matches!(answer, Some(Answered::Statistics(_))));
        let answer = Question::Server { hours: 24 }.answered(b"not json");
        assert!(answer.is_none());
    }
}
