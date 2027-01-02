//! What the page asks a gateway (`docs/protocol/orders.md` §"More of the
//! administration from the client"): every reading question with its address
//! ([`Question`]), and every order with its address, its body and what
//! Baylee Central is asked to sign for it ([`Order`]).
//!
//! An order goes in two steps. Central signs [`Order::token`] for one order on
//! one object, good for 30 seconds and once
//! (`central_client::Session::gateway_order_token`), and the gateway takes that
//! token inside [`Order::body`]. An order about the gateway itself is
//! [`Order::Own`]: Central's own word for it with everything it is about, so
//! nothing goes beside its token. A gateway or a Central from before these
//! questions answers `404` or `Rejected`: the page then has nothing to show,
//! and the session is as good as before.

use central_api::wire::{GatewayOrder, OrderName};
use serde_json::{Value, json};
use uuid::Uuid;

use super::card_use::CardList;
use super::cards::Coverage;
use super::games::Played;
use super::log::{Level, MAX_FIND};
use super::notices::Weight;
use super::server::UpdateMode;

/// The periods the statistics cover, in days.
pub const PERIODS: [u16; 4] = [7, 30, 90, 365];

/// The hours the server's measurements cover: up to a day at every gateway, and
/// a week and 90 days at one that keeps them ([`super::server::Server::kept_since`]).
pub const HOURS: [u16; 5] = [1, 6, 24, 7 * 24, 90 * 24];
/// The most a gateway has that keeps none.
pub const HOURS_IN_MEMORY: u16 = 24;

/// The longest reason of a ban, in characters: its player reads it.
pub const MAX_BAN_REASON: usize = 500;
/// The longest reason of a card block, in characters: players read it.
pub const MAX_BLOCK_REASON: usize = 200;
/// The longest announcement, in characters.
pub const MAX_ANNOUNCEMENT: usize = 300;
/// The longest line to a table, in characters.
pub const MAX_LINE: usize = 200;

/// How many cards a page of [`Question::CardUse`] has.
pub const CARDS_A_PAGE: u32 = 50;

/// How many a page of [`Question::WantedCards`] has.
pub const WANTED_A_PAGE: u32 = 500;

/// Which finished games.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sought {
    /// Of one kind; [`Played::Unknown`] for those nothing says it of.
    pub kind: Option<Played>,
    /// Of one format, by Scryfall's key.
    pub format: Option<String>,
    /// That this account sat in, by its id at the gateway.
    pub player: Option<String>,
    /// That somebody of this name sat in: a part of it, or a tag as `#af03`.
    pub name: Option<String>,
    /// Begun on this UTC day, `2026-12-24`.
    pub day: Option<String>,
    /// Older than this one: [`super::games::GamePage::next`].
    pub before: Option<String>,
}

/// Something the page asks a gateway.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// The games and players of a period. Answered with
    /// [`super::statistics::Statistics`].
    Statistics {
        /// One of [`PERIODS`].
        days: u16,
    },
    /// What became of the cards people played. Answered with
    /// [`super::card_use::CardUse`].
    CardUse {
        /// One of [`PERIODS`].
        days: u16,
        /// Which cards, and in which order.
        list: CardList,
        /// Only those of this coverage.
        coverage: Option<Coverage>,
        /// How many to skip; a page has [`CARDS_A_PAGE`].
        offset: u32,
    },
    /// The cards the decks stored there wait for. Answered with
    /// [`super::wanted_cards::WantedCards`].
    WantedCards {
        /// How many to skip; a page has [`WANTED_A_PAGE`].
        offset: u32,
    },
    /// Who wins. Answered with [`super::balance::Balance`].
    Balance {
        /// One of [`PERIODS`].
        days: u16,
        /// Only games in which nobody but people sat.
        people_only: bool,
    },
    /// When people play, and who comes and stays away. Answered with
    /// [`super::play_times::People`].
    People {
        /// One of [`PERIODS`].
        days: u16,
    },
    /// Lost connections, clocks and answer times. Answered with
    /// [`super::connections::Connections`].
    Connections {
        /// One of [`PERIODS`].
        days: u16,
    },
    /// How the house and the models do. Answered with
    /// [`super::ai_results::AiResults`].
    AiResults {
        /// One of [`PERIODS`].
        days: u16,
    },
    /// What is played and how it goes. Answered with [`super::modes::Modes`].
    Modes {
        /// One of [`PERIODS`].
        days: u16,
    },
    /// Finished games, the newest first. Answered with
    /// [`super::games::GamePage`].
    Games(Sought),
    /// The gateway's accounts. Answered with [`super::players::PlayerPage`].
    Players {
        /// A part of a display name, or a tag as `#af03`; empty for all.
        text: String,
        /// How many to skip.
        offset: u32,
    },
    /// What was played in a finished game. Answered with
    /// [`super::games::GameDecks`].
    GameDecks {
        /// Its id.
        game: String,
    },
    /// One account. Answered with [`super::players::Person`].
    Player {
        /// Its id at the gateway.
        id: String,
    },
    /// The decks it keeps there. Answered with [`super::players::Decks`].
    PlayerDecks {
        /// Its id at the gateway.
        id: String,
    },
    /// Cards by name. Answered with [`super::cards::CardPage`].
    Cards {
        /// A part of an English name, two characters or more.
        text: String,
    },
    /// The blocked cards and those that were. Answered with
    /// [`super::cards::BlockPage`].
    Blocks {
        /// How many to skip.
        offset: u32,
    },
    /// How far the cards of each set are. Answered with
    /// [`super::cards::Sets`].
    Sets,
    /// One set's cards. Answered with [`super::cards::SetCards`].
    Set {
        /// Its code.
        code: String,
    },
    /// The announcements, the newest first. Answered with
    /// [`super::notices::Announcements`].
    Announcements,
    /// How the running games stand. Answered with [`super::tables::Tables`].
    Tables,
    /// The machine and what runs on it. Answered with
    /// [`super::server::Server`].
    Server {
        /// One of [`HOURS`].
        hours: u16,
    },
    /// The machine as it is right now. Answered with
    /// [`super::machine::Machine`].
    Machine,
    /// The database and its backup. Answered with
    /// [`super::database::Database`].
    Database,
    /// What wants somebody, and what happened since they were last here.
    /// Answered with [`super::today::Today`].
    Today {
        /// Unix seconds; none for the last day.
        since: Option<i64>,
    },
    /// The gateway's own log, a page at a time. Answered with
    /// [`super::log::Log`].
    Log {
        /// The least grave there is to be.
        level: Level,
        /// Words to be found, at most [`super::log::MAX_FIND`] characters.
        text: String,
        /// The `next` of the page before.
        before: Option<i64>,
    },
    /// What went wrong, by its kind. Answered with [`super::log::Errors`].
    Errors {
        /// One of [`super::log::ERROR_DAYS`].
        days: u16,
    },
    /// What is set there, and its maintenance. Answered with
    /// [`super::settings::Settings`].
    Settings,
    /// What was ordered there, the newest first. Answered with
    /// [`super::ordered::Orders`].
    Orders {
        /// Older than this one: [`super::ordered::Orders::next`].
        before: Option<String>,
    },
}

impl Question {
    /// The address it is asked at.
    #[must_use]
    pub fn path(&self) -> String {
        match self {
            Self::Statistics { days } => format!("/manage/statistics?days={days}"),
            Self::CardUse {
                days,
                list,
                coverage,
                offset,
            } => {
                let (days, offset) = (days.to_string(), offset.to_string());
                address(
                    "/manage/statistics/cards",
                    &[
                        ("days", Some(&days)),
                        ("list", Some(list.key())),
                        ("coverage", coverage.map(Coverage::key)),
                        ("offset", (offset != "0").then_some(&*offset)),
                    ],
                )
            }
            Self::WantedCards { offset } => paged("/manage/cards/wanted", "q", "", *offset),
            Self::Balance { days, people_only } => {
                let only = if *people_only {
                    "&people_only=true"
                } else {
                    ""
                };
                format!("/manage/statistics/balance?days={days}{only}")
            }
            Self::People { days } => format!("/manage/statistics/people?days={days}"),
            Self::Connections { days } => format!("/manage/statistics/connections?days={days}"),
            Self::AiResults { days } => format!("/manage/statistics/ai?days={days}"),
            Self::Modes { days } => format!("/manage/statistics/modes?days={days}"),
            Self::Games(sought) => {
                let kind = sought.kind.map(Played::key);
                address(
                    "/manage/games",
                    &[
                        ("kind", kind),
                        ("format", sought.format.as_deref()),
                        ("player", sought.player.as_deref()),
                        ("name", sought.name.as_deref()),
                        ("day", sought.day.as_deref()),
                        ("before", sought.before.as_deref()),
                    ],
                )
            }
            Self::Players { text, offset } => paged("/manage/players", "q", text, *offset),
            Self::GameDecks { game } => format!("/manage/games/{}/decks", part(game)),
            Self::Player { id } => format!("/manage/players/{}", part(id)),
            Self::PlayerDecks { id } => format!("/manage/players/{}/decks", part(id)),
            Self::Cards { text } => address("/manage/cards", &[("q", Some(text))]),
            Self::Blocks { offset } => paged("/manage/cards/blocks", "q", "", *offset),
            Self::Sets => "/manage/sets".to_owned(),
            Self::Set { code } => format!("/manage/sets/{}", part(code)),
            Self::Announcements => "/manage/announcements".to_owned(),
            Self::Tables => "/manage/tables".to_owned(),
            Self::Server { hours } => format!("/manage/server?hours={hours}"),
            Self::Machine => "/manage/machine".to_owned(),
            Self::Database => "/manage/database".to_owned(),
            Self::Today { since } => {
                let since = since.map(|since| since.to_string());
                address("/manage/today", &[("since", since.as_deref())])
            }
            Self::Log {
                level,
                text,
                before,
            } => {
                let text: String = text.trim().chars().take(MAX_FIND).collect();
                let before = before.map(|before| before.to_string());
                address(
                    "/manage/log",
                    &[
                        ("level", Some(level.key())),
                        ("find", Some(&text)),
                        ("before", before.as_deref()),
                    ],
                )
            }
            Self::Errors { days } => format!("/manage/errors?days={days}"),
            Self::Settings => "/manage/settings".to_owned(),
            Self::Orders { before } => address("/manage/orders", &[("before", before.as_deref())]),
        }
    }
}

/// `path` with those of `pairs` that say something.
fn address(path: &str, pairs: &[(&str, Option<&str>)]) -> String {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    for (key, value) in pairs {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            query.append_pair(key, value);
        }
    }
    let query = query.finish();
    if query.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{query}")
    }
}

fn paged(path: &str, key: &str, text: &str, offset: u32) -> String {
    let offset = (offset > 0).then(|| offset.to_string());
    address(path, &[(key, Some(text)), ("offset", offset.as_deref())])
}

/// `text` as one part of a path: an id or a set's code. What is neither names
/// nothing.
fn part(text: &str) -> &str {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if !text.is_empty() && text.len() <= 64 && text.chars().all(plain) {
        text
    } else {
        "-"
    }
}

/// Something an administrator orders at a gateway, beside ending and following
/// a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ban an account. It leaves every table and is signed out.
    Ban {
        /// Its id at the gateway.
        account: String,
        /// Why, which its player reads: one line, at most [`MAX_BAN_REASON`].
        reason: String,
        /// When it ends, RFC 3339; none for never.
        until: Option<String>,
    },
    /// Lift an account's ban.
    LiftBan {
        /// Its id at the gateway.
        account: String,
    },
    /// Take a card out of play on this gateway.
    BlockCard {
        /// Its `CardIndex`.
        card: u32,
        /// Why, which players read: one line, at most [`MAX_BLOCK_REASON`].
        reason: String,
        /// When it ends, RFC 3339; none for never.
        until: Option<String>,
    },
    /// Put a card back into play.
    LiftBlock {
        /// The block's id.
        block: String,
    },
    /// Tell everybody on this gateway something.
    Announce {
        /// The text: one line, at most [`MAX_ANNOUNCEMENT`].
        text: String,
        /// How grave it is.
        weight: Weight,
        /// When what it speaks of begins, RFC 3339: a maintenance's countdown
        /// goes there. Needed for a maintenance, and for nothing else.
        starts_at: Option<String>,
        /// Until when it is shown, RFC 3339: at most 14 days on.
        until: String,
    },
    /// Take an announcement back.
    EndAnnouncement {
        /// Its id.
        announcement: String,
    },
    /// Say a line to one table, as the administration.
    Say {
        /// The game's id.
        game: String,
        /// The line, at most [`MAX_LINE`].
        text: String,
    },
    /// Take a person out of a waiting room.
    Remove {
        /// The game's id.
        game: String,
        /// Their account's id at the gateway.
        account: String,
    },
    /// One about the gateway itself: maintenance, a limit, a switch, its log,
    /// upkeep, a model's profile, updates, a restart, a backup.
    Own(GatewayOrder),
}

impl Order {
    /// The switch what becomes of a newer version of the gateway, to `mode`.
    #[must_use]
    pub fn update_mode(mode: UpdateMode) -> Option<Self> {
        Some(Self::Own(GatewayOrder::SetSwitch {
            switch: OrderName::new("updates")?,
            to: OrderName::new(mode.key())?,
        }))
    }

    /// `version` may be installed although no way leads back from it: the one
    /// the gateway asked about.
    #[must_use]
    pub fn update_yes(version: &str) -> Option<Self> {
        let version = OrderName::new(version)?;
        Some(Self::Own(GatewayOrder::AgreeToUpdate { version }))
    }

    /// The address it is posted to.
    #[must_use]
    pub fn path(&self) -> String {
        match self {
            Self::Ban { account, .. } => format!("/manage/players/{}/ban", part(account)),
            Self::LiftBan { account } => format!("/manage/players/{}/unban", part(account)),
            Self::BlockCard { .. } => "/manage/cards/blocks".to_owned(),
            Self::LiftBlock { block } => format!("/manage/cards/blocks/{}/lift", part(block)),
            Self::Announce { .. } => "/manage/announcements".to_owned(),
            Self::EndAnnouncement { announcement } => {
                format!("/manage/announcements/{}/end", part(announcement))
            }
            Self::Say { game, .. } => format!("/manage/games/{}/say", part(game)),
            Self::Remove { game, .. } => format!("/manage/games/{}/remove", part(game)),
            Self::Own(_) => "/manage/orders".to_owned(),
        }
    }

    /// What Central is asked to sign for it; none where an id is none, and
    /// there is nothing to order then.
    #[must_use]
    pub fn token(&self) -> Option<GatewayOrder> {
        let id = |text: &str| Uuid::parse_str(text).ok().map(Uuid::into_bytes);
        Some(match self {
            Self::Ban { account, .. } => GatewayOrder::Ban {
                account: id(account)?,
            },
            Self::LiftBan { account } => GatewayOrder::LiftBan {
                account: id(account)?,
            },
            Self::BlockCard { card, .. } => GatewayOrder::BlockCard { card: *card },
            Self::LiftBlock { block } => GatewayOrder::LiftBlock { block: id(block)? },
            Self::Announce { .. } => GatewayOrder::Announce {},
            Self::EndAnnouncement { announcement } => GatewayOrder::EndAnnouncement {
                announcement: id(announcement)?,
            },
            Self::Say { game, .. } => GatewayOrder::Say { game: id(game)? },
            Self::Remove { game, account } => GatewayOrder::Remove {
                game: id(game)?,
                account: id(account)?,
            },
            Self::Own(order) => order.clone(),
        })
    }

    /// The body it is posted with, `token` being Central's answer to
    /// [`Order::token`].
    #[must_use]
    pub fn body(&self, token: &str) -> Value {
        match self {
            Self::Ban { reason, until, .. } => {
                json!({"token": token, "reason": reason, "until": until})
            }
            Self::BlockCard {
                card,
                reason,
                until,
            } => json!({"token": token, "card": card, "reason": reason, "until": until}),
            Self::Announce {
                text,
                weight,
                starts_at,
                until,
            } => json!({
                "token": token, "text": text, "weight": weight.key(),
                "starts_at": starts_at, "until": until,
            }),
            Self::Say { text, .. } => json!({"token": token, "text": text}),
            Self::Remove { account, .. } => json!({"token": token, "account": account}),
            Self::Own(order) => json!({"token": token, "order": order}),
            Self::LiftBan { .. } | Self::LiftBlock { .. } | Self::EndAnnouncement { .. } => {
                json!({"token": token})
            }
        }
    }
}
