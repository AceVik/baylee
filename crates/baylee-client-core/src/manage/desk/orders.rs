//! What an administrator may have done, and the one question asked before it:
//! what happens, to whom, and what they have to say to it.

use central_api::admin::client::Change;
use central_api::reports::MAX_NOTE;

use super::central_orders::AtCentral;
use super::form::{Filled, Form};
use super::moments::written;
use super::own::Own;
use super::sheet::Weight;
use super::wanted::Trouble;
use crate::i18n::{Lang, Phrase};
use crate::manage::answers::Cap;
use crate::manage::asks::{MAX_ANNOUNCEMENT, MAX_BAN_REASON, MAX_BLOCK_REASON, MAX_LINE, Order};
use crate::manage::central::{AiSettings, Id, ReportState};
use crate::manage::notices::Weight as Heaviness;
use crate::manage::server::UpdateMode;
use crate::manage::{Kind, Stage};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
/// The longest reason for the end of a table a gateway passes on.
pub const MAX_CLOSE_REASON: usize = 200;

/// Something to be done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Intent {
    /// A game is ended or a table closed.
    Close {
        /// Which.
        game: String,
        /// What it is called.
        name: String,
        /// What it is.
        kind: Kind,
        /// How far it was when they asked. The order closes it however far it
        /// is.
        stage: Stage,
    },
    /// A line is said to a table.
    Say {
        /// Which.
        game: String,
        /// What it is called.
        name: String,
    },
    /// Somebody is taken out of a waiting room.
    Remove {
        /// Which.
        game: String,
        /// What it is called.
        table: String,
        /// Whom.
        account: String,
        /// What they are called.
        name: String,
    },
    /// Somebody is banned.
    Ban {
        /// Whom.
        account: String,
        /// What they are called.
        name: String,
    },
    /// A ban is lifted.
    LiftBan {
        /// Whose.
        account: String,
        /// What they are called.
        name: String,
    },
    /// A card is blocked.
    BlockCard {
        /// Its `CardIndex`.
        card: u32,
        /// Its name.
        name: String,
    },
    /// A block is lifted.
    LiftBlock {
        /// Which.
        block: String,
        /// The card's name.
        name: String,
    },
    /// What becomes of a newer version of the gateway.
    Updates {
        /// As it is.
        mode: UpdateMode,
    },
    /// A version is installed from which no way leads back.
    UpdateYes {
        /// Which.
        version: String,
    },
    /// Everybody is told something.
    Announce,
    /// They are told so no longer.
    EndAnnouncement {
        /// Which.
        id: String,
        /// What it says.
        text: String,
    },
    /// An AI player is switched on or off.
    AiEnabled {
        /// Which.
        account: Id,
        /// What it is called.
        name: String,
        /// On.
        enabled: bool,
    },
    /// The settings of all AI players.
    AiSettings {
        /// As they are.
        from: AiSettings,
        /// As they shall be.
        to: AiSettings,
    },
    /// Something about the gateway itself.
    Own(Own),
    /// Something Central does to an account, an AI player or a gateway.
    AtCentral(AtCentral),
    /// No AI player gets another match.
    StopAllAi,
    /// A report's state.
    ReportState {
        /// Which.
        report: Id,
        /// The state it shall have.
        state: ReportState,
        /// The revision that was read.
        revision: u32,
    },
    /// A note on a report.
    ReportNote {
        /// Which.
        report: Id,
    },
    /// A registered gateway is approved or disabled.
    GatewayApproval {
        /// Which.
        gateway: Id,
        /// What it is called.
        name: String,
        /// Approved.
        enabled: bool,
    },
}

/// What something done reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// People, cards, tables and announcements at the gateway.
    Play,
    /// The gateway itself.
    Gateway,
    /// Baylee Central.
    Central,
}

impl Intent {
    /// What it reaches.
    #[must_use]
    pub const fn reach(&self) -> Reach {
        match self {
            Self::Close { .. }
            | Self::Own(Own::SignOut { .. } | Own::Tell { .. } | Own::Stop { .. })
            | Self::Say { .. }
            | Self::Remove { .. }
            | Self::Ban { .. }
            | Self::LiftBan { .. }
            | Self::BlockCard { .. }
            | Self::LiftBlock { .. }
            | Self::Announce
            | Self::EndAnnouncement { .. } => Reach::Play,
            Self::Updates { .. } | Self::UpdateYes { .. } | Self::Own(_) => Reach::Gateway,
            Self::AiEnabled { .. }
            | Self::AiSettings { .. }
            | Self::AtCentral(_)
            | Self::StopAllAi
            | Self::ReportState { .. }
            | Self::ReportNote { .. }
            | Self::GatewayApproval { .. } => Reach::Central,
        }
    }

    /// Whether the gateway's operator lets it be done from here.
    #[must_use]
    pub const fn within(&self, cap: Cap) -> bool {
        match self.reach() {
            Reach::Play => !matches!(cap, Cap::Off),
            Reach::Gateway => matches!(cap, Cap::All),
            Reach::Central => true,
        }
    }
}

/// What is carried out, and by whom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed {
    /// The gateway ends a game or closes a table.
    Close {
        /// Which.
        game: String,
        /// Why, for its players.
        reason: String,
    },
    /// Another order at the gateway.
    Gateway(Order),
    /// A change at Central.
    Central(Change),
}

/// A number of choices beside the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    /// Of what.
    pub label: String,
    /// The choices.
    pub options: Vec<String>,
    /// The one that is chosen.
    pub chosen: usize,
}

/// What is typed into the question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed {
    /// What it is, and who reads it.
    pub label: String,
    /// The most characters.
    pub most: usize,
}

/// How a line of a form is filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asks {
    /// By typing. What stands there is [`Asked::text`].
    Written {
        /// The most characters.
        most: usize,
        /// It may have several lines.
        long: bool,
        /// Two of them fit beside each other.
        short: bool,
        /// Nobody reads it over a shoulder.
        secret: bool,
        /// What it can be filled with at a press.
        offers: Vec<String>,
        /// Goes up each time it was filled so.
        set: u32,
    },
    /// By choosing.
    Chosen {
        /// The choices, and which of them are made.
        options: Vec<(String, bool)>,
        /// Any number of them, not one.
        many: bool,
    },
}

/// A line of a form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What it is.
    pub label: String,
    /// What it wants.
    pub hint: Option<String>,
    /// How it is filled in.
    pub asks: Asks,
    /// It is why the form was not taken.
    pub wrong: bool,
}

/// The question in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// What is about to happen, and to whom.
    pub title: String,
    /// What it is done to, where the title does not say.
    pub about: Option<String>,
    /// The lines of a form.
    pub lines: Vec<Line>,
    /// What that means.
    pub body: Vec<String>,
    /// What there is to type.
    pub typed: Option<Typed>,
    /// What there is to choose.
    pub picks: Vec<Pick>,
    /// The button that does it.
    pub go: String,
    /// How that button looks.
    pub weight: Weight,
}

/// How long a ban or a block holds: none for good.
const HOLDS: [(Phrase, Option<i64>); 5] = [
    (Phrase::ManageForOneDay, Some(DAY)),
    (Phrase::ManageForSevenDays, Some(7 * DAY)),
    (Phrase::ManageForThirtyDays, Some(30 * DAY)),
    (Phrase::ManageForNinetyDays, Some(90 * DAY)),
    (Phrase::ManageUntilLifted, None),
];
/// What becomes of a newer version.
const MODES: [(Phrase, UpdateMode); 3] = [
    (Phrase::ManageUpdatesInstall, UpdateMode::Install),
    (Phrase::ManageUpdatesTell, UpdateMode::Tell),
    (Phrase::ManageUpdatesOff, UpdateMode::Off),
];

/// What `mode` is called.
pub(super) fn update_mode(mode: UpdateMode) -> Phrase {
    match mode {
        UpdateMode::Install => Phrase::ManageUpdatesInstall,
        UpdateMode::Tell => Phrase::ManageUpdatesTell,
        UpdateMode::Off => Phrase::ManageUpdatesOff,
    }
}
const WEIGHTS: [(Phrase, Heaviness); 3] = [
    (Phrase::ManageWeightNote, Heaviness::Note),
    (Phrase::ManageWeightWarning, Heaviness::Warning),
    (Phrase::ManageWeightMaintenance, Heaviness::Maintenance),
];
/// How long an announcement stands. A gateway takes 14 days at most.
const STANDS: [(Phrase, i64); 4] = [
    (Phrase::ManageForOneHour, HOUR),
    (Phrase::ManageForSixHours, 6 * HOUR),
    (Phrase::ManageForOneDay, DAY),
    (Phrase::ManageForSevenDays, 7 * DAY),
];
/// In how many minutes a maintenance begins.
const BEGINS: [i64; 5] = [5, 10, 15, 30, 60];

/// The question that stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// What it is about.
    pub intent: Intent,
    /// What is chosen in each of its picks.
    chosen: [usize; 3],
    /// What is filled into a form.
    pub(super) filled: Filled,
    /// The order is on its way.
    pub sent: bool,
    /// Why it was not carried out.
    pub trouble: Option<Trouble>,
}

impl Asked {
    /// The question before `intent`.
    #[must_use]
    pub fn new(intent: Intent) -> Self {
        let chosen = match &intent {
            Intent::Own(own) => own.first(),
            Intent::AtCentral(order) => order.first(),
            Intent::Ban { .. } => [1, 0, 0],
            Intent::BlockCard { .. } => [4, 0, 0],
            Intent::Announce => [0, 2, 2],
            Intent::Updates { mode } => [
                MODES.iter().position(|(_, of)| of == mode).unwrap_or(0),
                0,
                0,
            ],
            _ => [0; 3],
        };
        let filled = match &intent {
            Intent::AtCentral(AtCentral::Form(form)) => form.filled(),
            _ => Filled::default(),
        };
        Self {
            intent,
            chosen,
            filled,
            sent: false,
            trouble: None,
        }
    }

    /// Chooses `option` of `pick`, or in that line of a form.
    pub fn choose(&mut self, pick: usize, option: usize) {
        if self.sent {
            return;
        }
        if let Intent::AtCentral(AtCentral::Form(form)) = &self.intent {
            form.choose(&mut self.filled, pick, option);
        } else if let Some(chosen) = self.chosen.get_mut(pick) {
            *chosen = option;
        }
    }

    const fn form(&self) -> Option<&Form> {
        match &self.intent {
            Intent::AtCentral(AtCentral::Form(form)) => Some(form),
            _ => None,
        }
    }

    /// What stands in a line of a form.
    #[must_use]
    pub fn text(&self, line: usize) -> &str {
        self.filled.text(line)
    }

    /// The most characters of a line of a form, and whether it may have line
    /// breaks.
    #[must_use]
    pub fn room(&self, line: usize) -> (usize, bool) {
        self.form()
            .map_or((0, false), |form| (form.most(line), form.long(line)))
    }

    /// Whether there is enough to press for it, `text` being what was typed.
    #[must_use]
    pub fn ready(&self, text: &str, now: i64) -> bool {
        match &self.intent {
            Intent::AtCentral(AtCentral::Form(form)) => form.missing(&self.filled).is_none(),
            Intent::Own(_) => self.deed(text, now).is_some(),
            _ => self.most() == 0 || !text.trim().is_empty(),
        }
    }

    /// The first line of a form that still wants something.
    #[must_use]
    pub fn missing(&self) -> Option<usize> {
        self.form().and_then(|form| form.missing(&self.filled))
    }

    /// Whether it goes out without a question.
    pub(super) fn at_once(&self) -> bool {
        self.form().is_some_and(|form| form.at_once)
    }

    /// Whether it is a form with lines of its own.
    #[must_use]
    pub const fn is_form(&self) -> bool {
        self.form().is_some()
    }

    fn heaviness(&self) -> Heaviness {
        WEIGHTS[self.chosen[0].min(WEIGHTS.len() - 1)].1
    }

    /// The longest text it takes; 0 where there is nothing to type.
    #[must_use]
    pub const fn most(&self) -> usize {
        match &self.intent {
            Intent::Own(own) => own.most(),
            Intent::AtCentral(order) => order.most(),
            Intent::Close { .. } => MAX_CLOSE_REASON,
            Intent::Say { .. } => MAX_LINE,
            Intent::Ban { .. } => MAX_BAN_REASON,
            Intent::BlockCard { .. } => MAX_BLOCK_REASON,
            Intent::Announce => MAX_ANNOUNCEMENT,
            Intent::ReportNote { .. } => MAX_NOTE,
            _ => 0,
        }
    }

    /// Whether the text may have line breaks.
    #[must_use]
    pub const fn long(&self) -> bool {
        matches!(self.intent, Intent::ReportNote { .. })
    }

    fn typed(&self, lang: Lang) -> Option<Typed> {
        let label = match &self.intent {
            Intent::Close { .. } => Phrase::ManageEndReason,
            Intent::Ban { .. } => Phrase::ManageBanReason,
            Intent::BlockCard { .. } => Phrase::ManageBlockReason,
            Intent::Say { .. } => Phrase::ManageSayLine,
            Intent::Announce => Phrase::ManageAnnounceText,
            Intent::ReportNote { .. } => Phrase::ManageNoteText,
            Intent::Own(own) => return own.typed(lang),
            Intent::AtCentral(order) => return order.typed(lang),
            _ => return None,
        };
        Some(Typed {
            label: label.text(lang).to_owned(),
            most: self.most(),
        })
    }

    fn picks(&self, lang: Lang) -> Vec<Pick> {
        let pick = |at: usize, label: Phrase, options: Vec<String>| Pick {
            label: label.text(lang).to_owned(),
            chosen: self.chosen[at].min(options.len().saturating_sub(1)),
            options,
        };
        let say = |phrase: Phrase| phrase.text(lang).to_owned();
        match &self.intent {
            Intent::Own(own) => own.picks(lang, self.chosen),
            Intent::AtCentral(order) => order.picks(lang, self.chosen),
            Intent::Ban { .. } | Intent::BlockCard { .. } => vec![pick(
                0,
                Phrase::ManageHowLong,
                HOLDS.iter().map(|(name, _)| say(*name)).collect(),
            )],
            Intent::Updates { .. } => vec![pick(
                0,
                Phrase::ManageUpdates,
                MODES.iter().map(|(name, _)| say(*name)).collect(),
            )],
            Intent::Announce => {
                let mut picks = vec![
                    pick(
                        0,
                        Phrase::ManageWeight,
                        WEIGHTS.iter().map(|(name, _)| say(*name)).collect(),
                    ),
                    pick(
                        1,
                        Phrase::ManageStands,
                        STANDS.iter().map(|(name, _)| say(*name)).collect(),
                    ),
                ];
                if self.heaviness() == Heaviness::Maintenance {
                    let begins = BEGINS
                        .iter()
                        .map(|minutes| Phrase::ManageInMinutes.fill(lang, &[&minutes.to_string()]))
                        .collect();
                    picks.push(pick(2, Phrase::ManageBegins, begins));
                }
                picks
            }
            _ => Vec::new(),
        }
    }

    /// The question in words.
    #[must_use]
    pub fn said(&self, lang: Lang) -> Said {
        let (title, body, go, weight) = self.words(lang);
        let form = self.form();
        Said {
            title,
            about: form.and_then(Form::target),
            lines: form.map_or_default(|form| form.lines(&self.filled, lang)),
            body,
            typed: self.typed(lang),
            picks: self.picks(lang),
            go: go.text(lang).to_owned(),
            weight,
        }
    }

    #[expect(clippy::too_many_lines, reason = "one arm for each thing to be done")]
    fn words(&self, lang: Lang) -> (String, Vec<String>, Phrase, Weight) {
        let say = |phrase: Phrase| phrase.text(lang).to_owned();
        match &self.intent {
            Intent::Close {
                name, kind, stage, ..
            } => {
                let running = *stage == Stage::Playing;
                let mut body = vec![say(match stage {
                    Stage::Playing => Phrase::ManageEndBody,
                    Stage::Drafting => Phrase::ManageCloseDraft,
                    Stage::Waiting => Phrase::ManageCloseBody,
                })];
                if running && *kind == Kind::Ranked {
                    body.push(say(Phrase::ManageEndRanked));
                }
                let (title, go) = if running {
                    (Phrase::ManageEndTitle, Phrase::ManageEnd)
                } else {
                    (Phrase::ManageCloseTitle, Phrase::ManageCloseTable)
                };
                (title.fill(lang, &[name]), body, go, Weight::Danger)
            }
            Intent::Say { name, .. } => (
                Phrase::ManageSayTitle.fill(lang, &[name]),
                vec![say(Phrase::ManageSayBody)],
                Phrase::ManageSay,
                Weight::First,
            ),
            Intent::Remove { table, name, .. } => (
                Phrase::ManageRemoveTitle.fill(lang, &[name]),
                vec![Phrase::ManageRemoveBody.fill(lang, &[table])],
                Phrase::ManageRemove,
                Weight::Danger,
            ),
            Intent::Ban { name, .. } => (
                Phrase::ManageBanTitle.fill(lang, &[name]),
                vec![say(Phrase::ManageBanBody)],
                Phrase::ManageBan,
                Weight::Danger,
            ),
            Intent::LiftBan { name, .. } => (
                Phrase::ManageLiftBanTitle.fill(lang, &[name]),
                vec![say(Phrase::ManageLiftBanBody)],
                Phrase::ManageLiftBan,
                Weight::First,
            ),
            Intent::BlockCard { name, .. } => (
                Phrase::ManageBlockTitle.fill(lang, &[name]),
                vec![say(Phrase::ManageBlockBody)],
                Phrase::ManageBlock,
                Weight::Danger,
            ),
            Intent::LiftBlock { name, .. } => (
                Phrase::ManageLiftBlockTitle.fill(lang, &[name]),
                vec![say(Phrase::ManageLiftBlockBody)],
                Phrase::ManageLiftBlock,
                Weight::First,
            ),
            Intent::Updates { .. } => (
                say(Phrase::ManageUpdatesTitle),
                vec![say(Phrase::ManageUpdatesBody)],
                Phrase::BuildSave,
                Weight::First,
            ),
            Intent::UpdateYes { version } => (
                Phrase::ManageUpdateAsksTitle.fill(lang, &[version]),
                vec![say(Phrase::ManageUpdateAsksBody)],
                Phrase::ManageUpdateAsksGo,
                Weight::Danger,
            ),
            Intent::Announce => (
                say(Phrase::ManageAnnounceTitle),
                vec![say(match self.heaviness() {
                    Heaviness::Maintenance => Phrase::ManageAnnounceMaintenance,
                    _ => Phrase::ManageAnnounceBody,
                })],
                Phrase::ManageAnnounce,
                Weight::First,
            ),
            Intent::EndAnnouncement { text, .. } => (
                say(Phrase::ManageEndNoticeTitle),
                vec![format!("“{text}”"), say(Phrase::ManageEndNoticeBody)],
                Phrase::ManageEndNotice,
                Weight::Danger,
            ),
            Intent::AiEnabled { name, enabled, .. } => {
                let (title, body, go, weight) = if *enabled {
                    (
                        Phrase::ManageAiOnTitle,
                        Phrase::ManageAiOnBody,
                        Phrase::ManageSwitchOn,
                        Weight::First,
                    )
                } else {
                    (
                        Phrase::ManageAiOffTitle,
                        Phrase::ManageAiOffBody,
                        Phrase::ManageSwitchOff,
                        Weight::Danger,
                    )
                };
                (title.fill(lang, &[name]), vec![say(body)], go, weight)
            }
            Intent::AiSettings { from, to } => (
                say(Phrase::ManageAiSettingsTitle),
                changed(lang, from, to),
                Phrase::BuildSave,
                Weight::First,
            ),
            Intent::Own(own) => own.words(lang, self.chosen),
            Intent::AtCentral(order) => order.words(lang),
            Intent::StopAllAi => (
                say(Phrase::ManageStopAiTitle),
                vec![say(Phrase::ManageStopAiBody)],
                Phrase::ManageStopAi,
                Weight::Danger,
            ),
            Intent::ReportState { state, report, .. } => (
                Phrase::ManageReportStateTitle.fill(lang, &[report_state(lang, *state)]),
                vec![
                    crate::manage::central::written(*report),
                    say(Phrase::ManageReportStateBody),
                ],
                Phrase::ManageSet,
                Weight::First,
            ),
            Intent::ReportNote { report } => (
                say(Phrase::ManageNoteTitle),
                vec![
                    crate::manage::central::written(*report),
                    say(Phrase::ManageNoteBody),
                ],
                Phrase::ManageNoteAdd,
                Weight::First,
            ),
            Intent::GatewayApproval { name, enabled, .. } => {
                let (title, body, go, weight) = if *enabled {
                    (
                        Phrase::ManageApproveTitle,
                        Phrase::ManageApproveBody,
                        Phrase::ManageApprove,
                        Weight::First,
                    )
                } else {
                    (
                        Phrase::ManageDisableTitle,
                        Phrase::ManageDisableBody,
                        Phrase::ManageDisable,
                        Weight::Danger,
                    )
                };
                (title.fill(lang, &[name]), vec![say(body)], go, weight)
            }
        }
    }

    /// What is to be carried out at `now`, with what was typed. None while
    /// something is still to be typed.
    #[must_use]
    pub fn deed(&self, text: &str, now: i64) -> Option<Deed> {
        let text = text.trim();
        if self.most() > 0 && (text.is_empty() || text.chars().count() > self.most()) {
            return None;
        }
        let text = text.to_owned();
        let holds = || match HOLDS[self.chosen[0].min(HOLDS.len() - 1)].1 {
            Some(secs) => written(now + secs).map(Some),
            None => Some(None),
        };
        Some(match &self.intent {
            Intent::Close { game, .. } => Deed::Close {
                game: game.clone(),
                reason: text,
            },
            Intent::Say { game, .. } => Deed::Gateway(Order::Say {
                game: game.clone(),
                text,
            }),
            Intent::Remove { game, account, .. } => Deed::Gateway(Order::Remove {
                game: game.clone(),
                account: account.clone(),
            }),
            Intent::Ban { account, .. } => Deed::Gateway(Order::Ban {
                account: account.clone(),
                reason: text,
                until: holds()?,
            }),
            Intent::LiftBan { account, .. } => Deed::Gateway(Order::LiftBan {
                account: account.clone(),
            }),
            Intent::BlockCard { card, .. } => Deed::Gateway(Order::BlockCard {
                card: *card,
                reason: text,
                until: holds()?,
            }),
            Intent::LiftBlock { block, .. } => Deed::Gateway(Order::LiftBlock {
                block: block.clone(),
            }),
            Intent::Updates { .. } => Deed::Gateway(Order::update_mode(
                MODES[self.chosen[0].min(MODES.len() - 1)].1,
            )?),
            Intent::UpdateYes { version } => Deed::Gateway(Order::update_yes(version)?),
            Intent::Announce => Deed::Gateway(self.announcement(text, now)?),
            Intent::EndAnnouncement { id, .. } => Deed::Gateway(Order::EndAnnouncement {
                announcement: id.clone(),
            }),
            Intent::AiEnabled {
                account, enabled, ..
            } => Deed::Central(Change::SetAiEnabled {
                account: *account,
                enabled: *enabled,
            }),
            Intent::AiSettings { to, .. } => Deed::Central(Change::SetAiSettings {
                settings: (*to).into(),
            }),
            Intent::Own(own) => {
                let order = own.order(self.chosen, &text)?;
                if !order.readable()
                    || matches!(order, central_api::wire::GatewayOrder::PlanMaintenance { begins_at, .. } if begins_at <= now)
                {
                    return None;
                }
                Deed::Gateway(Order::Own(order))
            }
            Intent::AtCentral(AtCentral::Form(form)) => Deed::Central(form.change(&self.filled)?),
            Intent::AtCentral(order) => Deed::Central(order.change(self.chosen, &text)?),
            Intent::StopAllAi => Deed::Central(Change::StopAllAi {}),
            Intent::ReportState {
                report,
                state,
                revision,
            } => Deed::Central(Change::SetReportStatus {
                report: *report,
                status: state.status()?,
                expected_revision: Some(*revision),
            }),
            Intent::ReportNote { report } => Deed::Central(Change::AddReportNote {
                report: *report,
                text,
            }),
            Intent::GatewayApproval {
                gateway, enabled, ..
            } => Deed::Central(Change::SetGatewayApproval {
                gateway: *gateway,
                enabled: *enabled,
            }),
        })
    }

    fn announcement(&self, text: String, now: i64) -> Option<Order> {
        let weight = self.heaviness();
        let begins = BEGINS[self.chosen[2].min(BEGINS.len() - 1)] * MINUTE;
        let begins = (weight == Heaviness::Maintenance).then_some(now + begins);
        let stands = STANDS[self.chosen[1].min(STANDS.len() - 1)].1;
        Some(Order::Announce {
            text,
            weight,
            starts_at: match begins {
                Some(at) => Some(written(at)?),
                None => None,
            },
            // It stands on for that long after a maintenance began.
            until: written(begins.unwrap_or(now) + stands)?,
        })
    }

    /// The line once it was carried out.
    #[must_use]
    pub fn done(&self, lang: Lang) -> String {
        let of = |phrase: Phrase, name: &str| phrase.fill(lang, &[name]);
        match &self.intent {
            Intent::Close { name, stage, .. } => of(
                if *stage == Stage::Playing {
                    Phrase::ManageEnded
                } else {
                    Phrase::ManageClosed
                },
                name,
            ),
            Intent::Say { name, .. } => of(Phrase::ManageSaidDone, name),
            Intent::Remove { name, .. } => of(Phrase::ManageRemoved, name),
            Intent::Ban { name, .. } => of(Phrase::ManageBanned, name),
            Intent::LiftBan { name, .. } => of(Phrase::ManageBanLifted, name),
            Intent::BlockCard { name, .. } => of(Phrase::ManageBlocked, name),
            Intent::LiftBlock { name, .. } => of(Phrase::ManageBlockLifted, name),
            Intent::Updates { .. } => Phrase::ManageUpdatesSaved.text(lang).to_owned(),
            Intent::UpdateYes { version } => of(Phrase::ManageUpdateAgreed, version),
            Intent::Announce => Phrase::ManageAnnounced.text(lang).to_owned(),
            Intent::EndAnnouncement { .. } => Phrase::ManageNoticeEnded.text(lang).to_owned(),
            Intent::AiEnabled { name, enabled, .. } => of(
                if *enabled {
                    Phrase::ManageAiIsOn
                } else {
                    Phrase::ManageAiIsOff
                },
                name,
            ),
            Intent::AiSettings { .. } => Phrase::ManageAiSettingsSaved.text(lang).to_owned(),
            Intent::Own(own) => own.done(lang),
            Intent::AtCentral(order) => order.done(lang),
            Intent::StopAllAi => Phrase::ManageAiStopped.text(lang).to_owned(),
            Intent::ReportState { state, .. } => {
                of(Phrase::ManageReportStateSet, report_state(lang, *state))
            }
            Intent::ReportNote { .. } => Phrase::ManageNoteAdded.text(lang).to_owned(),
            Intent::GatewayApproval { name, enabled, .. } => of(
                if *enabled {
                    Phrase::ManageApproved
                } else {
                    Phrase::ManageDisabled
                },
                name,
            ),
        }
    }
}

/// A report's state in words.
#[must_use]
pub fn report_state(lang: Lang, state: ReportState) -> &'static str {
    match state {
        ReportState::New => Phrase::ManageReportNew,
        ReportState::Triaged => Phrase::ManageReportTriaged,
        ReportState::InProgress => Phrase::ManageReportInProgress,
        ReportState::Resolved => Phrase::ManageReportResolved,
        ReportState::WontFix => Phrase::ManageReportWontFix,
        ReportState::Duplicate => Phrase::ManageReportDuplicate,
        ReportState::Unknown => Phrase::ManageNotRecorded,
    }
    .text(lang)
}

/// Each setting of the AI players: its name and what it is.
#[must_use]
pub fn settings(lang: Lang, of: &AiSettings) -> [(String, String); 7] {
    let yes = |on: bool| {
        if on {
            Phrase::ActAnswerYes
        } else {
            Phrase::ActAnswerNo
        }
        .text(lang)
        .to_owned()
    };
    let name = |phrase: Phrase| phrase.text(lang).to_owned();
    let secs = |secs: u16| crate::manage::say::duration(lang, u64::from(secs));
    [
        (name(Phrase::ManageAiFillIn), yes(of.fill_in)),
        (name(Phrase::ManageAiFillAfter), secs(of.fill_in_after)),
        (
            name(Phrase::ManageAiDrain),
            crate::manage::say::duration(lang, u64::from(of.drain_minutes) * 60),
        ),
        (name(Phrase::ManageAiSeats), of.global_seats.to_string()),
        (name(Phrase::ManageAiReserve), of.host_reserve.to_string()),
        (
            name(Phrase::ManageAiCarousel),
            of.carousel_games.to_string(),
        ),
        (
            name(Phrase::ManageAiCarouselDaily),
            lang.grouped(u64::from(of.carousel_daily)),
        ),
    ]
}

/// What a change of the settings changes, a line for each.
fn changed(lang: Lang, from: &AiSettings, to: &AiSettings) -> Vec<String> {
    settings(lang, from)
        .into_iter()
        .zip(settings(lang, to))
        .filter(|(from, to)| from.1 != to.1)
        .map(|((name, was), (_, is))| format!("{name}: {was} → {is}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_798_137_000;

    fn ban() -> Asked {
        Asked::new(Intent::Ban {
            account: "0197a000-0000-7000-8000-000000000001".into(),
            name: "Mica#af03".into(),
        })
    }

    #[test]
    fn a_question_names_whom_it_is_about() {
        let said = ban().said(Lang::En);
        assert!(said.title.contains("Mica#af03"), "{}", said.title);
        assert_eq!(said.weight, Weight::Danger);
        assert_eq!(said.typed.expect("a reason").most, MAX_BAN_REASON);
    }

    #[test]
    fn nothing_is_carried_out_without_the_reason_it_needs() {
        let mut asked = ban();
        assert_eq!(asked.deed("  ", NOW), None);
        assert_eq!(asked.deed(&"x".repeat(501), NOW), None);
        let Some(Deed::Gateway(Order::Ban { reason, until, .. })) = asked.deed(" spam ", NOW)
        else {
            panic!("a ban");
        };
        assert_eq!(reason, "spam");
        assert_eq!(until.as_deref(), Some("2026-12-31T18:30:00Z"), "a week");
        asked.choose(0, 4);
        assert!(matches!(
            asked.deed("spam", NOW),
            Some(Deed::Gateway(Order::Ban { until: None, .. }))
        ));
        asked.sent = true;
        asked.choose(0, 0);
        assert_eq!(asked.said(Lang::En).picks[0].chosen, 4, "it is on its way");
    }

    #[test]
    fn only_a_maintenance_has_a_beginning() {
        let mut asked = Asked::new(Intent::Announce);
        assert_eq!(asked.said(Lang::De).picks.len(), 2);
        let Some(Deed::Gateway(Order::Announce {
            starts_at, until, ..
        })) = asked.deed("Update", NOW)
        else {
            panic!("an announcement");
        };
        assert_eq!(starts_at, None);
        assert_eq!(until, "2026-12-25T18:30:00Z");
        asked.choose(0, 2);
        asked.choose(1, 0);
        assert_eq!(asked.said(Lang::De).picks.len(), 3);
        let Some(Deed::Gateway(Order::Announce {
            starts_at, until, ..
        })) = asked.deed("Update", NOW)
        else {
            panic!("an announcement");
        };
        assert_eq!(starts_at.as_deref(), Some("2026-12-24T18:45:00Z"));
        assert_eq!(until, "2026-12-24T19:45:00Z", "an hour from its beginning");
    }

    #[test]
    fn a_change_of_settings_says_what_changes_and_nothing_else() {
        let from = AiSettings {
            fill_in_after: 60,
            ..AiSettings::default()
        };
        let to = AiSettings {
            fill_in_after: 90,
            ..from
        };
        let asked = Asked::new(Intent::AiSettings { from, to });
        assert_eq!(asked.said(Lang::En).body.len(), 1);
        assert!(matches!(
            asked.deed("", NOW),
            Some(Deed::Central(Change::SetAiSettings { .. }))
        ));
    }

    #[test]
    fn every_order_says_what_it_did() {
        let id = [1; 16];
        for lang in Lang::ALL {
            for intent in [
                Intent::StopAllAi,
                Intent::Announce,
                Intent::ReportNote { report: id },
                Intent::GatewayApproval {
                    gateway: id,
                    name: "Kitchen".into(),
                    enabled: false,
                },
                Intent::AiEnabled {
                    account: id,
                    name: "Quill".into(),
                    enabled: true,
                },
            ] {
                let asked = Asked::new(intent);
                assert!(!asked.done(lang).is_empty());
                let said = asked.said(lang);
                assert!(!said.go.is_empty() && !said.body.is_empty());
            }
        }
    }
}
