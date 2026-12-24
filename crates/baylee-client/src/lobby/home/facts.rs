//! What the lobby knows, as the table says it.

use super::places::Ways;
use super::{Home, Said};
use crate::lobby::header::{self, activity};
use crate::lobby::{LobbyState, Screen, parts};
use crate::shellkit::header::Reach;
use crate::update::{Shown, UpdateNotice};
use baylee_client_core::challenges::api::{self, Tier};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::home::book::Book;
use baylee_client_core::lobby::home::step::{self, Waiting};
use baylee_client_core::lobby::home::{League, Left, News, Page, Place, Says, Stand, Tasks, Why};
use baylee_client_core::lobby::strips::{self, Strip};
use bevy::prelude::*;
use std::time::Duration;

/// The player's best rank and rating, as a line, told by the module that
/// reads the ladder.
#[derive(Resource, Default, PartialEq, Clone, Debug)]
pub(in crate::lobby) struct Rank(pub(in crate::lobby) Option<String>);

/// What the lying book wears of the player's ladder and medals, told by the
/// same module.
#[derive(Resource, Default, PartialEq, Clone, Copy, Debug)]
pub(in crate::lobby) struct Worn {
    /// The league they play in, once placed.
    pub(in crate::lobby) league: Option<League>,
    /// Whether their record is there and holds no game yet.
    pub(in crate::lobby) unplayed: bool,
    /// The metal of their best medal.
    pub(in crate::lobby) award: Option<Tier>,
}

/// Reads the lobby again when it changed, and once in a while for the hours
/// a task has left.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn read(
    time: Res<Time<Real>>,
    home: Res<Home>,
    state: Res<LobbyState>,
    ways: Res<Ways>,
    (rank, worn): (Res<Rank>, Res<Worn>),
    portraits: Option<Res<crate::shellkit::avatar::Portraits>>,
    (staged, update): (Option<Res<Staged>>, Option<Res<UpdateNotice>>),
    mut said: ResMut<Said>,
    mut waited: Local<Duration>,
    mut told: Local<Option<String>>,
) {
    if home.fit.is_none() {
        return;
    }
    *waited += time.delta();
    let due = *waited >= Duration::from_secs(20);
    // A download writes its progress there every frame; only the version counts.
    let version = header::version_news(update.as_deref()).map(Shown::version);
    let news = version != told.as_deref();
    if !(due
        || home.is_changed()
        || state.is_changed()
        || rank.is_changed()
        || worn.is_changed()
        || portraits.as_ref().is_some_and(Res::is_changed)
        || news
        || staged.as_ref().is_some_and(Res::is_changed))
    {
        return;
    }
    *waited = Duration::ZERO;
    if news {
        *told = version.map(str::to_owned);
    }
    let next = if let Some(staged) = staged {
        staged.says.clone()
    } else {
        let mut says = says(&state, &ways, (rank.0.clone(), *worn, told.clone()), now());
        if let Some(page) = &mut says.page {
            page.pictured = header::handle(&state)
                .zip(portraits.as_deref())
                .is_some_and(|(handle, all)| all.of(&handle).is_some());
        }
        says
    };
    said.set_if_neq(Said(next));
}

/// A table laid out by hand, for a picture or a measurement.
#[derive(Resource, Clone, Default)]
pub(crate) struct Staged {
    /// What the table says.
    pub(crate) says: Says,
    /// The lines of the sheet on Play's step; `None` leaves them the lobby's.
    pub(crate) sheet: Option<Vec<Waiting>>,
    /// The guest book's pages, opened; `None` leaves them the lobby's.
    pub(crate) book: Option<Book>,
    /// The picture in the book's oval, by its place among the client's own.
    pub(crate) face: Option<&'static str>,
    /// The picture in the oval of the book as it lies on the table.
    pub(crate) picture: Option<&'static str>,
}

fn now() -> i64 {
    i64::try_from(parts::now_secs()).unwrap_or(0)
}

/// How a place that wants an account of Baylee Central stands before its own
/// module is asked.
fn wants_an_account(state: &LobbyState) -> Option<Stand> {
    if state.lobby.offline() || activity::reach(state) == Reach::Down {
        Some(Stand::Barred(Why::Unreachable))
    } else if state.lobby.guest() || state.lobby.token().is_none() {
        Some(Stand::Barred(Why::SignIn))
    } else {
        None
    }
}

/// Everything the table says about this lobby, with the player's rank and the
/// version there is news of.
pub(super) fn says(
    state: &LobbyState,
    ways: &Ways,
    (rank, worn, version): (Option<String>, Worn, Option<String>),
    now: i64,
) -> Says {
    let barred = wants_an_account(state);
    let mut says = Says::default();
    for place in Place::ALL {
        says.stands[place as usize] = match place {
            Place::Play | Place::Profile => Stand::Open,
            Place::Ranked => match ways.ranked {
                Some(way) => barred.unwrap_or_else(|| way(state).0),
                None => Stand::Missing,
            },
            Place::Adventure => ways.adventure.map_or(Stand::Missing, |way| way(state).0),
            Place::Tower => barred.unwrap_or(if state.tower_live() {
                Stand::Open
            } else {
                Stand::Missing
            }),
            Place::Tasks => barred.unwrap_or(if state.can_enter_challenges() {
                Stand::Open
            } else {
                Stand::Missing
            }),
        };
    }
    says.kinds = kinds(state);
    says.back =
        strips::strip(&state.lobby).map(|strip| strips::painted_words(&state.lobby, &strip));
    says.tables = step::count(state.lobby.games(), &[]);
    if says.stand(Place::Tasks) == Stand::Open {
        says.tasks = tasks(state, now);
    }
    says.page = page(state, rank, worn, version);
    says
}

/// How the three things on Play's step stand: a table and a draft want a
/// server and somebody signed in to it, a guest as well as an account, and
/// the house always plays.
pub(in crate::lobby) fn kinds(state: &LobbyState) -> [Stand; 3] {
    let lobby = &state.lobby;
    let away = lobby.offline() || activity::reach(state) == Reach::Down;
    let table = if strips::strip(lobby).is_some() {
        Stand::Open
    } else if away {
        Stand::Barred(Why::Unreachable)
    } else if !lobby.games_can_start() {
        Stand::Barred(Why::NoHost)
    } else {
        Stand::Open
    };
    let draft = if away {
        Stand::Barred(Why::Unreachable)
    } else if lobby.token().is_none() {
        Stand::Barred(Why::SignIn)
    } else {
        Stand::Open
    };
    [table, draft, Stand::Open]
}

/// How the challenges stand: the newest live one of each cadence.
fn tasks(state: &LobbyState, now: i64) -> Option<Tasks> {
    let model = &state.challenges.model;
    let live = |kind: api::Kind| {
        model
            .catalogue
            .iter()
            .filter(|task| {
                !task.withdrawn
                    && task.description.period.kind == kind
                    && task.description.period.live_at(now)
            })
            .max_by_key(|task| task.description.period.starts_at)
    };
    let open = |kind| {
        live(kind)
            .filter(|task| !model.solved(task.id))
            .and_then(|task| Left::until(now, task.description.period.ends_at))
    };
    if let Some(left) = open(api::Kind::Daily) {
        return Some(Tasks::New(left));
    }
    if let Some(left) = open(api::Kind::Weekly) {
        return Some(Tasks::Week(left));
    }
    (live(api::Kind::Daily).is_some() || live(api::Kind::Weekly).is_some()).then_some(Tasks::Done)
}

/// The guest book's page.
fn page(
    state: &LobbyState,
    rank: Option<String>,
    worn: Worn,
    version: Option<String>,
) -> Option<Page> {
    let lang = state.lobby.lang();
    let news = match strips::strip(&state.lobby) {
        Some(Strip::Playing { .. }) => Some(News::Game),
        Some(Strip::Seated { .. }) => Some(News::Table),
        None => None,
    };
    if state.lobby.offline() {
        // Whoever was here before the connection went is still in the book,
        // with what they wore then.
        let known = header::handle(state).and_then(|handle| named(&handle));
        return Some(Page {
            league: worn.league.filter(|_| known.is_some()),
            guest: known.is_none(),
            name: known.unwrap_or_else(|| Phrase::HomeGuest.text(lang).into()),
            rank: Some(Phrase::HomeNotConnected.text(lang).into()),
            news: Some(News::Connect),
            ..Page::default()
        });
    }
    if state.lobby.guest() {
        return Some(Page {
            name: Phrase::HomeGuest.text(lang).into(),
            news: news.or(Some(News::SignIn)),
            guest: true,
            ..Page::default()
        });
    }
    if !matches!(state.lobby.screen(), Screen::Table) {
        return None;
    }
    let deck = || state.lobby.next_deck().map(|d| News::Deck(d.name.clone()));
    Some(Page {
        name: named(&header::handle(state)?)?,
        rank,
        news: news
            .or(version.map(News::Version))
            .or(worn.unplayed.then_some(News::First))
            .or_else(deck),
        league: worn.league,
        award: worn.award,
        ..Page::default()
    })
}

/// The name in a handle, once it is there: the header has a placeholder while
/// it is still on its way.
fn named(handle: &str) -> Option<String> {
    let name = handle.split('#').next().unwrap_or_default().trim();
    (!name.is_empty() && name != "\u{2026}").then(|| name.into())
}
