//! The orders about the gateway itself ([`GatewayOrder`]) and the question before
//! each: maintenance, limits, switches, language models, upkeep, the log, its
//! versions, a restart and a backup.

use central_api::wire::{GatewayOrder, OrderName};

use super::moments::Clock;
use super::orders::{Pick, Typed};
use super::sheet::Weight;
use crate::i18n::{Lang, Phrase};
use crate::manage::ordered::{self, MODES};
use crate::manage::say;

/// In how many minutes a maintenance begins.
const BEGINS: [u16; 6] = [0, 5, 10, 15, 30, 60];
/// How many minutes it lasts: a gateway takes four hours at most.
const LASTS: [u16; 5] = [15, 30, 60, 120, 240];

/// The hours of the reader's day a dated maintenance is offered for: early,
/// at noon and in the evening.
const HOURS: [i64; 3] = [6, 12, 20];
/// How many of the next ones are on offer.
const OFFERED: usize = 6;

/// The next times a dated maintenance can begin, none within the hour.
fn begins(hour: Clock) -> Vec<i64> {
    let midnight = hour.today() * 86_400 - i64::from(hour.offset);
    (0..4)
        .flat_map(|day| HOURS.map(|at| midnight + day * 86_400 + at * 3_600))
        .filter(|at| *at >= hour.now + 2 * 3_600)
        .take(OFFERED)
        .collect()
}

/// How many minutes a part of the log says more: a gateway takes an hour at most.
const LOGS: [u16; 3] = [15, 30, 60];

/// Something to be done to the gateway itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Own {
    /// End this player's sessions here.
    SignOut {
        /// The account at this gateway.
        account: String,
        /// Its handle for confirmation.
        name: String,
    },
    /// A private administration notice.
    Tell {
        /// Who receives it.
        account: String,
        /// Their handle.
        name: String,
    },
    /// Remove only this gateway's copy of an account.
    Delete {
        /// The account at this gateway.
        account: String,
        /// Its handle for confirmation.
        name: String,
    },
    /// Stop a running game without a custom reason.
    Stop {
        /// The game id.
        game: String,
        /// The name of its table.
        name: String,
        /// Whether to explain what happens to the rating.
        ranked: bool,
    },
    /// Schedule a UTC start and tell everybody why.
    Plan {
        /// How many games may be ended.
        ends: u64,
        /// How many must continue.
        stays: u64,
        /// The reader's clock at the last full hour, from which the next
        /// times on offer are counted.
        hour: Clock,
    },
    /// Withdraw this particular schedule.
    DropPlan(String),
    /// Who can sign in as a player, starting with the current choice.
    SignIn(usize),
    /// No new game starts for a while.
    Maintenance {
        /// How many games it could end now.
        ends: u64,
        /// How many go on whatever is chosen.
        stays: u64,
    },
    /// It is over, or called off.
    EndMaintenance,
    /// A limit is changed.
    Limit {
        /// Which: the gateway's own word.
        key: String,
        /// What it is; none for no bound.
        value: Option<u64>,
        /// The least, the most and the usual.
        range: [u32; 3],
    },
    /// A switch is turned.
    Switch {
        /// Which: the gateway's own word.
        key: String,
        /// On.
        on: bool,
    },
    /// A language model may be chosen, or not.
    Model {
        /// At which seat agent.
        host: String,
        /// Its id there.
        profile: String,
        /// What it is called.
        name: String,
        /// It may.
        enabled: bool,
    },
    /// The database is tidied up.
    Upkeep {
        /// How: the gateway's own word.
        task: String,
        /// How long it took last time, in milliseconds.
        took_ms: Option<u64>,
    },
    /// A part of the log says more for a while.
    Log {
        /// Which: the gateway's own word.
        part: String,
    },
    /// Somebody looks for a newer version now.
    Look,
    /// A newer version is installed, whatever is set for updates.
    Install {
        /// Which.
        version: String,
        /// How many games it waits for.
        games: usize,
    },
    /// A newer version is not installed.
    Hold {
        /// Which.
        version: String,
    },
    /// The way back that waits is called off.
    Stay {
        /// The version that runs.
        version: String,
        /// The one that was to be gone back to.
        back: String,
    },
    /// The gateway goes back a version.
    Back {
        /// To which.
        version: String,
        /// From which.
        from: String,
        /// How many games it waits for.
        games: usize,
    },
    /// A part is started anew.
    Restart {
        /// Which.
        part: Restarts,
        /// How many games it waits for.
        games: usize,
    },
    /// A backup is made now.
    Backup {
        /// How long the last one took, in seconds.
        took: Option<u64>,
    },
}

/// What can be started anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restarts {
    /// The agent with its engines, and the gateway around it.
    Agent,
    /// The gateway alone.
    Gateway,
}

impl Restarts {
    /// The part the gateway calls `key`.
    #[must_use]
    pub fn of(key: &str) -> Option<Self> {
        match key {
            "agent" => Some(Self::Agent),
            "gateway" => Some(Self::Gateway),
            _ => None,
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Gateway => "gateway",
        }
    }

    fn name(self, lang: Lang) -> &'static str {
        match self {
            Self::Agent => Phrase::ManagePartAgent,
            Self::Gateway => Phrase::ManageThisGateway,
        }
        .text(lang)
    }

    fn question(self, lang: Lang, games: usize) -> Words {
        let body = match self {
            Self::Agent => Phrase::ManageRestartAgentBody,
            Self::Gateway => Phrase::ManageRestartGatewayBody,
        };
        (
            Phrase::ManageRestartTitle.fill(lang, &[self.name(lang)]),
            vec![
                body.text(lang).to_owned(),
                waits_for(lang, games, Phrase::ManageWaitsAnHour),
            ],
            Phrase::ManageRestart,
            Weight::First,
        )
    }
}

/// What a limit is called; the gateway's own word for one this client does not
/// know.
#[must_use]
pub fn limit(lang: Lang, key: &str) -> String {
    let phrase = match key {
        "tables" => Phrase::ManageLimitTables,
        "tables_a_player" => Phrase::ManageLimitTablesAPlayer,
        "ai_seats_a_player" => Phrase::ManageLimitAiSeats,
        "guests" => Phrase::ManageLimitGuests,
        "reports_an_hour" => Phrase::ManageLimitReports,
        "reconnect_secs" => Phrase::ManageLimitReconnect,
        "room_grace_secs" => Phrase::ManageLimitRoomGrace,
        "relayed_calls" => Phrase::ManageLimitRelayedCalls,
        other => return other.to_owned(),
    };
    phrase.text(lang).to_owned()
}

/// The value of the limit `key` in words: a time where it is one.
#[must_use]
pub fn limited(lang: Lang, key: &str, value: Option<u64>) -> String {
    match value {
        None => Phrase::ManageNoBound.text(lang).to_owned(),
        Some(secs) if key.ends_with("_secs") => say::duration(lang, secs),
        Some(count) => lang.grouped(count),
    }
}

/// What a switch is called.
#[must_use]
pub fn switch(lang: Lang, key: &str) -> String {
    let phrase = match key {
        "chat" => Phrase::ManageSwitchChat,
        "card_table" => Phrase::ManageSwitchCardTable,
        "ban_lists" => Phrase::ManageSwitchBanLists,
        "call_relay" => Phrase::ManageSwitchCallRelay,
        "updates" => Phrase::ManageUpdates,
        other => return other.to_owned(),
    };
    phrase.text(lang).to_owned()
}

/// What a task of the upkeep is called.
#[must_use]
pub fn task(lang: Lang, key: &str) -> String {
    let phrase = match key {
        "analyse" => Phrase::ManageUpkeepAnalyse,
        "vacuum" => Phrase::ManageUpkeepVacuum,
        "tallies" => Phrase::ManageUpkeepTallies,
        other => return other.to_owned(),
    };
    phrase.text(lang).to_owned()
}

/// What a part of the log is called.
#[must_use]
pub fn log(lang: Lang, key: &str) -> String {
    let phrase = match key {
        "gateway" => Phrase::ManageLogGateway,
        "play" => Phrase::ManageLogPlay,
        "chat" => Phrase::ManageSwitchChat,
        "central" => Phrase::ManageLogCentral,
        "models" => Phrase::ManageLogModels,
        other => return other.to_owned(),
    };
    phrase.text(lang).to_owned()
}

/// What an order is called that whoever starts the programs carries out; the
/// gateway's own word for one this client does not know.
#[must_use]
pub fn order_named(lang: Lang, order: &str) -> String {
    let phrase = match order {
        "look_for_update" => Phrase::ManageUpdateLook,
        "install_update" => Phrase::ManageUpdateAsksGo,
        "hold_update" => Phrase::ManageHold,
        "go_back" => Phrase::ManageGoBack,
        "restart_part" => Phrase::ManageRestart,
        "start_backup" => Phrase::ManageBackupStart,
        other => return other.to_owned(),
    };
    phrase.text(lang).to_owned()
}

/// Why they did not carry it out, as one sentence; the gateway's own word for a
/// reason this client does not know.
#[must_use]
pub fn refusal(lang: Lang, why: &str) -> String {
    let phrase = match why {
        "unknown" => Phrase::ManageRefusedUnknown,
        "busy" => Phrase::ManageRefusedBusy,
        "operator" => Phrase::ManageRefusedOperator,
        "off" => Phrase::ManageUpdatesAreOff,
        "built" => Phrase::ManageRefusedBuilt,
        "barred" => Phrase::ManageRefusedBarred,
        "failed" => Phrase::ManageRefusedFailed,
        "withdrawn" => Phrase::ManageRefusedWithdrawn,
        "gone" => Phrase::ManageRefusedGone,
        "unreachable" => Phrase::ManageRefusedUnreachable,
        "games" => Phrase::ManageRefusedGames,
        "often" => Phrase::ManageRefusedOften,
        "disk" => Phrase::ManageRefusedDisk,
        "silent" => Phrase::ManageRefusedSilent,
        other => return other.to_owned(),
    };
    phrase.text(lang).to_owned()
}

fn option<T: Copy>(of: &[T], chosen: usize) -> T {
    of[chosen.min(of.len() - 1)]
}

/// The question in words: its title, what that means, the button and how it
/// looks.
pub(super) type Words = (String, Vec<String>, Phrase, Weight);

impl Own {
    /// What is chosen before anybody chooses: a maintenance in ten minutes, for
    /// an hour, that ends no game.
    pub(super) const fn first(&self) -> [usize; 3] {
        match self {
            Self::Maintenance { .. } => [2, 2, 0],
            Self::Plan { .. } => [0, 2, 0],
            Self::SignIn(mode) => [*mode, 0, 0],
            _ => [0; 3],
        }
    }

    /// The most characters it takes; 0 where there is nothing to type.
    pub(super) const fn most(&self) -> usize {
        match self {
            Self::Limit { .. } => 10,
            Self::Plan { .. } => 257,
            Self::Tell { .. } => 240,
            _ => 0,
        }
    }

    pub(super) fn typed(&self, lang: Lang) -> Option<Typed> {
        let label = match self {
            Self::Plan { .. } => Phrase::ManageDatedLine,
            Self::Tell { .. } => Phrase::ManagePrivateLine,
            Self::Limit { key, .. } if key.ends_with("_secs") => Phrase::ManageNewSeconds,
            Self::Limit { .. } => Phrase::ManageNewValue,
            _ => return None,
        };
        Some(Typed {
            label: label.text(lang).to_owned(),
            most: self.most(),
        })
    }

    pub(super) fn picks(&self, lang: Lang, chosen: [usize; 3]) -> Vec<Pick> {
        let span = |minutes: u16| say::duration(lang, u64::from(minutes) * 60);
        let pick = |label: Phrase, options: Vec<String>, chosen: usize| Pick {
            label: label.text(lang).to_owned(),
            chosen: chosen.min(options.len() - 1),
            options,
        };
        match self {
            Self::Maintenance { .. } | Self::Plan { .. } => {}
            Self::SignIn(_) => {
                let options = MODES.map(|(_, phrase)| phrase.text(lang).to_owned());
                return vec![pick(Phrase::ManagePartDoor, options.into(), chosen[0])];
            }
            Self::Log { .. } => {
                let lasts = LOGS.into_iter().map(span).collect();
                return vec![pick(Phrase::ManageLasts, lasts, chosen[0])];
            }
            _ => return Vec::new(),
        }
        let begins: Vec<String> = if let Self::Plan { hour, .. } = self {
            let at = |at: i64| hour.moment(lang, at);
            begins(*hour).into_iter().map(at).collect()
        } else {
            let after = |minutes: &u16| match minutes {
                0 => Phrase::ManageAtOnce.text(lang).to_owned(),
                minutes => Phrase::ManageInMinutes.fill(lang, &[&minutes.to_string()]),
            };
            BEGINS.iter().map(after).collect()
        };
        let games = [Phrase::ManageGamesKept, Phrase::ManageGamesEnd];
        let picks: [(Phrase, Vec<String>); 3] = [
            (Phrase::ManageBegins, begins),
            (Phrase::ManageLasts, LASTS.into_iter().map(span).collect()),
            (
                Phrase::ManageGamesThen,
                games.map(|games| games.text(lang).to_owned()).into(),
            ),
        ];
        picks
            .into_iter()
            .zip(chosen)
            .map(|((label, options), chosen)| pick(label, options, chosen))
            .collect()
    }

    pub(super) fn words(&self, lang: Lang, chosen: [usize; 3]) -> Words {
        let say = |phrase: Phrase| phrase.text(lang).to_owned();
        match self {
            Self::Maintenance { ends, stays } => maintenance(lang, *ends, *stays, chosen[2] != 0),
            Self::Plan { ends, stays, .. } => dated(lang, *ends, *stays, chosen[2] != 0),
            Self::SignIn(_) => (
                say(Phrase::ManagePartDoor),
                vec![say(Phrase::ManageSignInHere)],
                Phrase::ManageChangeDoor,
                Weight::First,
            ),
            Self::Tell { name, .. }
            | Self::SignOut { name, .. }
            | Self::Delete { name, .. }
            | Self::Stop { name, .. } => self.at_table(lang, name),
            Self::EndMaintenance | Self::DropPlan(_) => (
                say(Phrase::ManageMaintenanceEndTitle),
                vec![say(Phrase::ManageMaintenanceEndBody)],
                Phrase::ManageMaintenanceEnd,
                Weight::First,
            ),
            Self::Limit { key, value, range } => {
                let [least, most, usual] = range.map(|n| limited(lang, key, Some(n.into())));
                let now = limited(lang, key, *value);
                (
                    Phrase::ManageLimitTitle.fill(lang, &[&limit(lang, key)]),
                    vec![
                        Phrase::ManageLimitBody.fill(lang, &[&now, &least, &most, &usual]),
                        say(Phrase::ManageLimitFrom),
                    ],
                    Phrase::ManageSet,
                    Weight::First,
                )
            }
            Self::Switch { key, on } => turned(
                lang,
                &switch(lang, key),
                *on,
                match (on, &**key) {
                    (true, _) => Phrase::ManageSwitchOnBody,
                    (false, "chat") => Phrase::ManageChatOffBody,
                    (false, "call_relay") => Phrase::ManageCallRelayOffBody,
                    (false, _) => Phrase::ManageReadingOffBody,
                },
            ),
            Self::Model { name, enabled, .. } => turned(
                lang,
                name,
                *enabled,
                if *enabled {
                    Phrase::ManageModelOnBody
                } else {
                    Phrase::ManageModelOffBody
                },
            ),
            Self::Upkeep { task: key, took_ms } => {
                let mut body: Vec<String> = match &**key {
                    "analyse" => Some(Phrase::ManageAnalyseBody),
                    "vacuum" => Some(Phrase::ManageVacuumBody),
                    "tallies" => Some(Phrase::ManageTalliesBody),
                    _ => None,
                }
                .into_iter()
                .map(say)
                .collect();
                body.extend(
                    took_ms.map(|ms| Phrase::ManageTookLast.fill(lang, &[&took(lang, ms)])),
                );
                (
                    Phrase::ManageStartTitle.fill(lang, &[&task(lang, key)]),
                    body,
                    Phrase::ManageStart,
                    Weight::First,
                )
            }
            Self::Log { part } => (
                Phrase::ManageLogAsk.fill(lang, &[&log(lang, part)]),
                vec![say(Phrase::ManageLogBody), say(Phrase::ManageLogOnlyOne)],
                Phrase::ManageLogRaise,
                Weight::First,
            ),
            Self::Look
            | Self::Install { .. }
            | Self::Hold { .. }
            | Self::Stay { .. }
            | Self::Back { .. } => self.of_versions(lang),
            Self::Restart { part, games } => part.question(lang, *games),
            Self::Backup { took } => {
                let last = |secs| Phrase::ManageTookLast.fill(lang, &[&say::duration(lang, secs)]);
                (
                    say(Phrase::ManageBackupTitle),
                    [say(Phrase::ManageBackupBody)]
                        .into_iter()
                        .chain(took.map(last))
                        .collect(),
                    Phrase::ManageStart,
                    Weight::First,
                )
            }
        }
    }

    fn at_table(&self, lang: Lang, name: &str) -> Words {
        let (body, go, weight) = match self {
            Self::Tell { .. } => (
                Phrase::ManagePrivateHere,
                Phrase::ManageTellPlayer,
                Weight::First,
            ),
            Self::SignOut { .. } => (
                Phrase::ManageSignOutHereBody,
                Phrase::ManageSignOutHere,
                Weight::Danger,
            ),
            Self::Delete { .. } => (
                Phrase::ManageDeleteHereBody,
                Phrase::ManageDeleteHere,
                Weight::Danger,
            ),
            Self::Stop { ranked, .. } => {
                let mut body = vec![Phrase::ManageStopBody.text(lang).to_owned()];
                if *ranked {
                    body.push(Phrase::ManageEndRanked.text(lang).to_owned());
                }
                return (
                    Phrase::ManageEndTitle.fill(lang, &[name]),
                    body,
                    Phrase::ManageStopHere,
                    Weight::Danger,
                );
            }
            _ => unreachable!("only a player or game has a name here"),
        };
        (
            name.to_owned(),
            vec![body.text(lang).to_owned()],
            go,
            weight,
        )
    }

    /// The questions about the gateway's versions. Before anybody goes back they
    /// read where to, that the database stays, what the updates pass over from
    /// then on, and how many games it waits for.
    fn of_versions(&self, lang: Lang) -> Words {
        let say = |phrase: Phrase| phrase.text(lang).to_owned();
        let of = |phrase: Phrase, version: &str| phrase.fill(lang, &[version]);
        match self {
            Self::Install { version, games } => (
                of(Phrase::ManageUpdateAsksTitle, version),
                vec![
                    say(Phrase::ManageInstallBody),
                    waits_for(lang, *games, Phrase::ManageWaitsADay),
                ],
                Phrase::ManageUpdateAsksGo,
                Weight::First,
            ),
            Self::Hold { version } => (
                of(Phrase::ManageHoldTitle, version),
                vec![say(Phrase::ManageHoldBody)],
                Phrase::ManageHold,
                Weight::First,
            ),
            Self::Stay { version, back } => (
                of(Phrase::ManageStayTitle, version),
                vec![of(Phrase::ManageStayBody, back)],
                Phrase::ManageStay,
                Weight::First,
            ),
            Self::Back {
                version,
                from,
                games,
            } => (
                of(Phrase::ManageGoBackTitle, version),
                vec![
                    Phrase::ManageGoBackBody.fill(lang, &[from, version]),
                    say(Phrase::ManageGoBackKeeps),
                    of(Phrase::ManageGoBackPasses, from),
                    waits_for(lang, *games, Phrase::ManageWaitsADay),
                ],
                Phrase::ManageGoBack,
                Weight::Danger,
            ),
            _ => (
                say(Phrase::ManageUpdateLookTitle),
                vec![say(Phrase::ManageUpdateLookBody)],
                Phrase::ManageUpdateLook,
                Weight::First,
            ),
        }
    }

    /// What Central signs and the gateway carries out. None while what was typed
    /// is no value it takes.
    pub(super) fn order(&self, chosen: [usize; 3], text: &str) -> Option<GatewayOrder> {
        Some(match self {
            Self::Plan { hour, .. } => {
                let begins = option(&begins(*hour), chosen[0]);
                return ordered::plan(text, begins, option(&LASTS, chosen[1]), chosen[2] != 0);
            }
            Self::DropPlan(plan) => GatewayOrder::DropPlan {
                plan: ordered::id(plan)?,
            },
            Self::SignIn(was) => {
                if chosen[0] == *was {
                    return None;
                }
                GatewayOrder::SetSignIn {
                    mode: MODES.get(chosen[0])?.0,
                }
            }
            Self::SignOut { account, .. } => GatewayOrder::SignOutPlayer {
                account: ordered::id(account)?,
            },
            Self::Delete { account, .. } => GatewayOrder::DeletePlayer {
                account: ordered::id(account)?,
            },
            Self::Tell { account, .. } => GatewayOrder::TellPlayer {
                account: ordered::id(account)?,
                text: ordered::line(text)?,
            },
            Self::Stop { game, .. } => GatewayOrder::StopGame {
                game: ordered::id(game)?,
            },
            Self::Maintenance { .. } => GatewayOrder::BeginMaintenance {
                starts_in: option(&BEGINS, chosen[0]),
                minutes: option(&LASTS, chosen[1]),
                end_games: chosen[2] != 0,
            },
            Self::EndMaintenance => GatewayOrder::EndMaintenance {},
            Self::Limit { key, value, range } => {
                let to: u32 = text.parse().ok()?;
                let [least, most, _] = *range;
                if !(least..=most).contains(&to) || *value == Some(to.into()) {
                    return None;
                }
                GatewayOrder::SetLimit {
                    limit: OrderName::new(key)?,
                    to,
                }
            }
            Self::Switch { key, on } => GatewayOrder::SetSwitch {
                switch: OrderName::new(key)?,
                to: OrderName::new(if *on { "on" } else { "off" })?,
            },
            Self::Model {
                host,
                profile,
                enabled,
                ..
            } => GatewayOrder::SetProfile {
                host: OrderName::new(host)?,
                profile: OrderName::new(profile)?,
                enabled: *enabled,
            },
            Self::Upkeep { task, .. } => GatewayOrder::Upkeep {
                task: OrderName::new(task)?,
            },
            Self::Log { part } => GatewayOrder::RaiseLog {
                part: OrderName::new(part)?,
                minutes: option(&LOGS, chosen[0]),
            },
            Self::Look => GatewayOrder::LookForUpdate {},
            Self::Install { version, .. } => GatewayOrder::InstallUpdate {
                version: OrderName::new(version)?,
            },
            Self::Hold { version } | Self::Stay { back: version, .. } => GatewayOrder::HoldUpdate {
                version: OrderName::new(version)?,
            },
            Self::Back { version, .. } => GatewayOrder::GoBack {
                version: OrderName::new(version)?,
            },
            Self::Restart { part, .. } => GatewayOrder::RestartPart {
                part: OrderName::new(part.key())?,
            },
            Self::Backup { .. } => GatewayOrder::StartBackup {},
        })
    }

    pub(super) fn done(&self, lang: Lang) -> String {
        let of = |phrase: Phrase, name: &str| phrase.fill(lang, &[name]);
        let turned = |name: &str, on: bool| {
            of(
                if on {
                    Phrase::ManageTurnedOn
                } else {
                    Phrase::ManageTurnedOff
                },
                name,
            )
        };
        match self {
            Self::Maintenance { .. } | Self::Plan { .. } => {
                Phrase::ManageMaintenancePlanned.text(lang).to_owned()
            }
            Self::EndMaintenance | Self::DropPlan(_) => {
                Phrase::ManageMaintenanceOver.text(lang).to_owned()
            }
            Self::SignOut { .. } => Phrase::ManageSignedOutHere.text(lang).into(),
            Self::Delete { .. } => Phrase::ManageOrderedDelete.text(lang).into(),
            Self::Tell { .. } => Phrase::ManageToldPlayer.text(lang).into(),
            Self::Stop { name, .. } => of(Phrase::ManageEnded, name),
            Self::SignIn(_) => Phrase::ManageOrderedDoor.text(lang).into(),
            Self::Limit { key, .. } => of(Phrase::ManageLimitChanged, &limit(lang, key)),
            Self::Switch { key, on } => turned(&switch(lang, key), *on),
            Self::Model { name, enabled, .. } => turned(name, *enabled),
            Self::Upkeep { task: key, .. } => of(Phrase::ManageUpkeepStarted, &task(lang, key)),
            Self::Log { part } => of(Phrase::ManageLogRaised, &log(lang, part)),
            Self::Look => Phrase::ManageUpdateLooking.text(lang).to_owned(),
            Self::Install { version, .. } => of(Phrase::ManageUpdateAgreed, version),
            Self::Hold { version } => of(Phrase::ManageHeldBack, version),
            Self::Stay { version, .. } => of(Phrase::ManageStays, version),
            Self::Back { version, .. } => of(Phrase::ManageGoesBack, version),
            Self::Restart { part, .. } => of(Phrase::ManageRestarting, part.name(lang)),
            Self::Backup { .. } => Phrase::ManageBackupBegun.text(lang).to_owned(),
        }
    }
}

/// The question before a maintenance: of the running games it ends `ends` where
/// it is to end any, and `stays` go on whatever is chosen.
fn maintenance(lang: Lang, ends: u64, stays: u64, end_them: bool) -> Words {
    let count = |phrase: Phrase, count: u64| phrase.fill(lang, &[&lang.grouped(count)]);
    let mut body = vec![Phrase::ManageMaintenanceBody.text(lang).to_owned()];
    let weight = if end_them {
        body.push(count(Phrase::ManageMaintenanceEnds, ends));
        body.push(count(Phrase::ManageMaintenanceStays, stays));
        Weight::Danger
    } else {
        body.push(count(Phrase::ManageMaintenanceKeeps, ends + stays));
        Weight::First
    };
    (
        Phrase::ManageMaintenanceTitle.text(lang).to_owned(),
        body,
        Phrase::ManageMaintenancePlan,
        weight,
    )
}

/// The same for one at a moment of its own.
fn dated(lang: Lang, ends: u64, stays: u64, end_them: bool) -> Words {
    let mut words = maintenance(lang, ends, stays, end_them);
    words
        .1
        .push(Phrase::ManageOtherMoment.text(lang).to_owned());
    words
}

/// How many running games something waits for, and for how long, in `phrase`.
fn waits_for(lang: Lang, games: usize, phrase: Phrase) -> String {
    if games == 0 {
        return Phrase::ManageWaitsForNone.text(lang).to_owned();
    }
    phrase.fill(
        lang,
        &[&lang.grouped(u64::try_from(games).unwrap_or(u64::MAX))],
    )
}

/// The question before `name` is switched on or off.
fn turned(lang: Lang, name: &str, on: bool, body: Phrase) -> Words {
    let (title, go, weight) = if on {
        (
            Phrase::ManageTurnOnTitle,
            Phrase::ManageSwitchOn,
            Weight::First,
        )
    } else {
        (
            Phrase::ManageTurnOffTitle,
            Phrase::ManageSwitchOff,
            Weight::Danger,
        )
    };
    let body = vec![body.text(lang).to_owned()];
    (title.fill(lang, &[name]), body, go, weight)
}

/// How long a task took: in milliseconds while it is under a second.
pub(super) fn took(lang: Lang, ms: u64) -> String {
    if ms < 1000 {
        #[expect(clippy::cast_precision_loss, reason = "under a thousand")]
        say::millis(lang, ms as f64)
    } else {
        say::duration(lang, ms / 1000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every() -> Vec<Own> {
        let limit = |key: &str| Own::Limit {
            key: key.into(),
            value: Some(120),
            range: [10, 600, 90],
        };
        let mut all = vec![
            Own::Maintenance { ends: 5, stays: 2 },
            Own::EndMaintenance,
            Own::Model {
                host: "home".into(),
                profile: "gemma".into(),
                name: "Gemma".into(),
                enabled: false,
            },
        ];
        for key in [
            "tables",
            "tables_a_player",
            "ai_seats_a_player",
            "guests",
            "reports_an_hour",
            "reconnect_secs",
            "room_grace_secs",
            "relayed_calls",
            "of_tomorrow",
        ] {
            all.push(limit(key));
        }
        for key in [
            "chat",
            "card_table",
            "ban_lists",
            "call_relay",
            "of_tomorrow",
        ] {
            for on in [false, true] {
                all.push(Own::Switch {
                    key: key.into(),
                    on,
                });
            }
        }
        for key in ["analyse", "vacuum", "tallies", "of_tomorrow"] {
            all.push(Own::Upkeep {
                task: key.into(),
                took_ms: Some(4200),
            });
        }
        for part in [
            "gateway",
            "play",
            "chat",
            "central",
            "models",
            "of_tomorrow",
        ] {
            all.push(Own::Log { part: part.into() });
        }
        let version = || "0.6.1".to_owned();
        all.extend([
            Own::Look,
            Own::Hold { version: version() },
            Own::Stay {
                version: version(),
                back: "0.6.0".into(),
            },
            Own::Backup { took: None },
            Own::Backup { took: Some(200) },
        ]);
        for games in [0, 3] {
            all.push(Own::Install {
                version: version(),
                games,
            });
            all.push(going_back(games));
            for part in [Restarts::Agent, Restarts::Gateway] {
                all.push(Own::Restart { part, games });
            }
        }
        all
    }

    #[test]
    fn every_order_is_asked_about_and_told_in_every_language() {
        for lang in Lang::ALL {
            for own in every() {
                let (title, body, go, _) = own.words(lang, own.first());
                assert!(!title.is_empty() && !body.is_empty(), "{lang:?} {own:?}");
                assert!(!go.text(lang).is_empty() && !own.done(lang).is_empty());
            }
        }
    }

    #[test]
    fn new_orders_go_through_the_dialog_with_exact_targets_and_freshness() {
        use super::super::orders::{Asked, Deed, Intent};
        use crate::manage::asks::Order;
        let account = uuid::Uuid::now_v7().to_string();
        let target = || account.clone();
        let name = || "River".to_owned();
        let plan = || Own::Plan {
            ends: 1,
            stays: 0,
            hour: Clock {
                now: 1_800_000_000,
                offset: 3_600,
            },
        };
        for (own, text, fresh) in [
            (
                Own::SignOut {
                    account: target(),
                    name: name(),
                },
                "",
                false,
            ),
            (
                Own::Tell {
                    account: target(),
                    name: name(),
                },
                "Private",
                false,
            ),
            (
                Own::Delete {
                    account: target(),
                    name: name(),
                },
                "",
                true,
            ),
            (
                Own::Stop {
                    game: target(),
                    name: name(),
                    ranked: false,
                },
                "",
                true,
            ),
            (Own::SignIn(1), "", true),
            (Own::DropPlan(target()), "", false),
            (plan(), "2030-01-02 12:45 Upgrade", false),
        ] {
            let mut asked = Asked::new(Intent::Own(own.clone()));
            if matches!(own, Own::SignIn(_)) {
                asked.choose(0, 2);
            }
            let Some(Deed::Gateway(Order::Own(order))) = asked.deed(text, 1_800_000_000) else {
                panic!("{own:?}");
            };
            assert_eq!(order.fresh(), fresh);
            for lang in Lang::ALL {
                assert!(!asked.said(lang).go.is_empty() && !asked.done(lang).is_empty());
            }
        }
        let mut asked = Asked::new(Intent::Own(plan()));
        for bad in [
            "2030-02-31 12:45 Upgrade",
            "2020-01-01 12:45 Upgrade",
            "2030-01-02 12:45",
            "2030-01-02",
            "2030-01-02 Upgrade",
            "2030-01-02 12:45 a\nb",
        ] {
            assert!(asked.deed(bad, 1_800_000_000).is_none());
        }
        // 15 January 2027, 09:00 on a clock an hour ahead of UTC.
        assert_eq!(
            asked.said(Lang::En).picks[0].options[..2],
            ["12:00", "20:00"]
        );
        asked.choose(0, 1);
        asked.choose(2, 1);
        let Some(Deed::Gateway(Order::Own(GatewayOrder::PlanMaintenance {
            begins_at, text, ..
        }))) = asked.deed("Upgrade", 1_800_000_000)
        else {
            panic!("a message alone begins at what is chosen")
        };
        assert_eq!(
            crate::manage::desk::moments::written(begins_at).as_deref(),
            Some("2027-01-15T19:00:00Z")
        );
        assert_eq!(text, "Upgrade");
        let Some(Deed::Gateway(Order::Own(order))) =
            asked.deed("2030-01-02 12:45 Upgrade", 1_800_000_000)
        else {
            panic!()
        };
        assert!(order.fresh());
        assert!(
            matches!(order, GatewayOrder::PlanMaintenance { text, ends_games: true, minutes: 60, .. } if text == "Upgrade")
        );
    }

    /// What ends games says how many before it is ordered, looks like it, and is
    /// never what is chosen beforehand.
    #[test]
    fn a_maintenance_ends_no_game_unless_that_is_chosen() {
        let own = Own::Maintenance { ends: 5, stays: 2 };
        let (_, body, _, weight) = own.words(Lang::En, own.first());
        assert_eq!(weight, Weight::First);
        assert!(body[1].contains('7'), "{body:?}");
        assert_eq!(
            own.order(own.first(), ""),
            Some(GatewayOrder::BeginMaintenance {
                starts_in: 10,
                minutes: 60,
                end_games: false
            })
        );
        let (_, body, _, weight) = own.words(Lang::En, [0, 4, 1]);
        assert_eq!(weight, Weight::Danger);
        assert!(body[1].contains('5') && body[2].contains('2'), "{body:?}");
        assert_eq!(
            own.order([0, 4, 1], ""),
            Some(GatewayOrder::BeginMaintenance {
                starts_in: 0,
                minutes: 240,
                end_games: true
            })
        );
    }

    fn going_back(games: usize) -> Own {
        Own::Back {
            version: "0.5.4".into(),
            from: "0.6.0".into(),
            games,
        }
    }

    /// Before anybody goes back they read where to and from where, that the
    /// database stays, what updates pass over from then on and until when, and
    /// how many games it waits for.
    #[test]
    fn going_back_says_what_it_means_before_it_is_ordered() {
        for lang in Lang::ALL {
            let (title, body, _, weight) = going_back(3).words(lang, [0; 3]);
            assert!(title.contains("0.5.4"), "{title}");
            assert_eq!(body.len(), 4, "{lang:?}");
            assert!(body[0].contains("0.5.4") && body[0].contains("0.6.0"));
            assert_eq!(body[1], Phrase::ManageGoBackKeeps.text(lang));
            assert!(body[2].contains("0.6.0") && !body[2].contains("0.5.4"));
            assert!(body[3].contains('3') && body[3].contains("24"));
            assert_eq!(weight, Weight::Danger);
            let (_, body, ..) = going_back(0).words(lang, [0; 3]);
            assert_eq!(body[3], Phrase::ManageWaitsForNone.text(lang));
        }
        let name = |name: &str| OrderName::new(name).unwrap();
        let ordered = |own: Own| own.order([0; 3], "");
        assert_eq!(
            ordered(going_back(3)),
            Some(GatewayOrder::GoBack {
                version: name("0.5.4")
            })
        );
        // Whoever stays calls the older version off, not the one that runs.
        assert_eq!(
            ordered(Own::Stay {
                version: "0.6.0".into(),
                back: "0.5.4".into()
            }),
            Some(GatewayOrder::HoldUpdate {
                version: name("0.5.4")
            })
        );
    }

    /// A word of a newer gateway is shown as it came, and every one there is has
    /// a sentence of its own.
    #[test]
    fn every_refusal_of_whoever_starts_the_programs_is_said() {
        for lang in Lang::ALL {
            let mut said: Vec<String> = [
                "unknown",
                "busy",
                "operator",
                "off",
                "built",
                "barred",
                "failed",
                "withdrawn",
                "gone",
                "unreachable",
                "games",
                "often",
                "disk",
                "silent",
                "of_tomorrow",
            ]
            .map(|why| refusal(lang, why))
            .into();
            said.sort_unstable();
            said.dedup();
            assert_eq!(said.len(), 15, "{lang:?}");
            for order in [
                "look_for_update",
                "install_update",
                "hold_update",
                "go_back",
                "restart_part",
                "start_backup",
            ] {
                assert_ne!(order_named(lang, order), order, "{lang:?}");
            }
        }
        assert_eq!(refusal(Lang::En, "of_tomorrow"), "of_tomorrow");
    }

    #[test]
    fn a_limit_is_ordered_only_within_its_bounds_and_where_it_changes() {
        let own = Own::Limit {
            key: "tables".into(),
            value: Some(120),
            range: [10, 600, 90],
        };
        for no in ["", "9", "601", "120", "many", "-20", "20.5", "99999999999"] {
            assert_eq!(own.order([0; 3], no), None, "{no}");
        }
        for yes in ["10", "600", "121"] {
            assert!(own.order([0; 3], yes).is_some(), "{yes}");
        }
    }
}
