//! What the book is told, and what it asks.

use super::journal::{Panel, Stats};
use super::{Book, Page};
use crate::lobby::home;
use crate::lobby::profilebook::{Ask, Best, DeckRating, Machines, Person, Played, Reading, Told};
use crate::lobby::replays::{self, Online};
use crate::lobby::{LobbyState, Mailbox};
use baylee_account::ranked::Outcome;
use baylee_client_core::awards::Awards;
use baylee_client_core::lobby::profilebook::Chapter;
use baylee_client_core::lobby::profilebook::story::Seen as Confirmed;
use bevy::prelude::*;

/// How often the ratings of the shelf are looked up while the own book is
/// open: they come in by themselves, without a word to this module.
const AGAIN: f32 = 0.5;

/// Does what the book asks.
pub(super) fn asked(
    mut asks: MessageReader<Ask>,
    reading: Res<Reading>,
    mut page: ResMut<Page>,
    mut book: ResMut<Book>,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    mut prefs: Option<ResMut<crate::prefs::Prefs>>,
) {
    for ask in asks.read() {
        let book = book.bypass_change_detection();
        match ask {
            Ask::Close => page.close(),
            Ask::Format(format) => book.journal.turn_to(*format),
            Ask::Season(season) => book.journal.turn_to_season(*season),
            Ask::Player(handle) => page.open(handle),
            Ask::Preview => {
                if let Some(key) = book.mine.as_deref().filter(|k| super::valid_handle(k)) {
                    page.open(key);
                    page.preview = true;
                }
            }
            Ask::Show(id, shown) => {
                if let Some(prefs) = prefs.as_mut()
                    && state.has_central_account()
                    && state.lobby.decks().iter().any(|d| d.id == *id)
                {
                    prefs.edit().profile_covers.insert(id.clone(), *shown);
                }
            }
            Ask::Retry => super::visit::retry(book, &mut page, &state),
            Ask::Watch(game) => book.visits.watch(game, reading.leaf()),
            // An older page of Central's, and of what the gateway keeps of the
            // same days: one press for both.
            Ask::Older if page.handle.is_none() || page.handle == book.mine && !page.preview => {
                book.games.read_on();
                if state.replays.online == Online::Read && state.replays.library.more_online() {
                    replays::ask_older(&mut state, &mailbox);
                }
            }
            Ask::Older => book.visits.older(),
            Ask::Sheet(chapter) => {
                let known = book.owner.as_ref().is_some_and(|o| o.public_id.is_some());
                if known && book.mine.is_some() {
                    let panel = if *chapter == Chapter::Look {
                        Panel::Showcase
                    } else {
                        Panel::Journey
                    };
                    page.sheet = true;
                    book.journal.unfold(panel, &mut state, &mailbox);
                }
            }
        }
    }
}

/// Everything known of one player.
pub(super) fn person(book: &Book, key: &str) -> Person {
    let own = book.mine.as_deref() == Some(key);
    let entry = book.known.get(key);
    let visited = book.visited.as_ref().filter(|v| !own && v.handle == key);
    // An answer has come, and there is nothing in it.
    let unawarded = visited.is_some_and(|v| {
        let none = |awards: &Awards| awards.medals.is_empty() && awards.distinctions.is_empty();
        !v.first && !v.held.failed && v.held.awards.as_ref().is_none_or(none)
    });
    let awards = if own {
        book.private.awards.clone()
    } else {
        // Without them the ranked page still has its standings to show.
        visited
            .filter(|_| !unawarded)
            .and_then(|v| v.held.awards.clone())
    };
    let mut person = Person {
        public: default(),
        key: key.to_owned(),
        profile: entry.and_then(|e| e.profile.clone()),
        awards,
        reading: entry.is_none(),
        failed: entry.is_some_and(|e| e.failed),
        closed: entry.is_some_and(|e| e.closed),
        unawarded,
    };
    if let Some(a) = visited {
        person.public.awards = if a.held.failed {
            super::super::profilebook::facts::Status::Failed
        } else {
            default()
        };
    }
    person
}

/// What the lobby's own ladder knows of the decks on the shelf.
fn ratings(state: &LobbyState) -> std::collections::BTreeMap<String, DeckRating> {
    state
        .lobby
        .decks()
        .iter()
        .filter_map(|deck| {
            let known = crate::lobby::ranked::native::recorded_deck(state, deck)?;
            let rating = DeckRating {
                rank: known.rank,
                elo: known.elo,
                placement_games: known.placement_games,
                record: None,
            };
            Some((deck.id.clone(), rating))
        })
        .collect()
}

fn machines(record: &baylee_client_core::aiplayers::Record) -> Machines {
    let mut all = Machines {
        beaten: record.beaten().map(str::to_owned).collect(),
        ..Machines::default()
    };
    for (_, tally) in record.by_kind() {
        all.wins = all.wins.saturating_add(tally.wins);
        all.games = all.games.saturating_add(tally.games());
    }
    all
}

/// What the book was last told from: both revisions, whose it is, and
/// whether a sheet lies over it.
type Seen = (u64, u64, Option<String>, bool, bool, Option<usize>);

fn overlay(
    page: &Page,
    book: &Book,
    social: Option<&crate::social::SocialHost>,
) -> Option<(Person, bool)> {
    use super::super::profilebook::facts::Status;
    use baylee_client_core::social::card::Relation;
    let key = page.handle.as_deref()?;
    let own = book.mine.as_deref() == Some(key);
    let preview = page.preview && own;
    let mut p = person(book, key);
    let awards = book.visited.as_ref().filter(|a| a.handle == key);
    if preview {
        p.awards = awards.and_then(|a| a.held.awards.clone());
    }
    book.visits.fill(&mut p, preview);
    if !p.closed
        && !preview
        && let Some(machine) = social.and_then(crate::social::SocialHost::machine)
    {
        let card = machine.person_card(key, false);
        if !machine.me().guest && !matches!(card.relation, Relation::Me | Relation::Blocked) {
            p.public.contact = card
                .tag
                .map(|tag| (tag, card.relation == Relation::Stranger));
        }
    }
    if !p.closed
        && let Some(a) = awards
    {
        p.public.awards = if a.held.failed {
            Status::Failed
        } else if a.first {
            Status::Reading
        } else {
            Status::Ready
        };
        p.unawarded = !a.first
            && a.held
                .awards
                .as_ref()
                .is_none_or(|a| a.medals.is_empty() && a.distinctions.is_empty());
    }
    Some((p, own && !preview))
}

/// Tells the book what stands here, whenever that changed.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn the_book(
    social: Option<Res<crate::social::SocialHost>>,
    time: Res<Time<Real>>,
    page: Res<Page>,
    book: Res<Book>,
    state: Res<LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    reading: Res<Reading>,
    mut told: ResMut<Told>,
    mut last: Local<Option<Seen>>,
    mut looked: Local<f32>,
) {
    let sheet = page.sheet || page.just_closed;
    let now = (
        book.revision,
        book.journal.revision,
        page.handle.clone(),
        sheet,
        page.preview,
        page.bookmark,
    );
    let own = reading.own_chapter().is_some();
    let at = time.elapsed_secs();
    let again = (own || page.handle.is_some()) && at - *looked > AGAIN;
    let same = last.as_ref() == Some(&now);
    if same && !again && !settings.as_ref().is_some_and(DetectChanges::is_changed) {
        return;
    }
    if again {
        *looked = at;
    }
    *last = Some(now);
    let journal = &book.journal;
    let mine = book.mine.as_deref();
    let current = book.own_profile();
    let stats = Stats::over(&journal.data.games);
    let format = current.map(|p| journal.format(p)).or(journal.format);
    let next = Told {
        bookmark: page.bookmark,
        own: mine.map_or_default(|key| person(&book, key)),
        over: overlay(&page, &book, social.as_deref()),
        sheet,
        played: mine.and_then(|_| book.games.listed(true)),
        visited: page
            .handle
            .as_deref()
            .and_then(|handle| super::games::visited(&book, handle)),
        seen: journal
            .data
            .games
            .iter()
            .map(|game| Confirmed {
                id: game.id,
                replay: game
                    .replay_id
                    .map(|id| uuid::Uuid::from_bytes(id).to_string()),
                seat: game.seat,
                format: game.format,
                at: game.observed,
                won: (game.result != Outcome::Draw).then(|| game.won()),
                elo: (game.elo, game.delta),
                deck: (game.deck_elo, game.deck_delta),
            })
            .collect(),
        games: journal
            .data
            .games
            .iter()
            .map(|game| Played {
                day: None,
                format: game.format,
                won: (game.result != Outcome::Draw).then(|| game.won()),
                elo: game.elo,
                delta: game.delta,
            })
            .collect(),
        best: Best {
            elo: stats.peak,
            gain: stats.gain,
        },
        streak: (stats.best > 0).then_some(stats.best),
        machines: super::draw::own_record(&state, settings.as_deref()).map(machines),
        pins: journal
            .data
            .pins
            .iter()
            .filter(|pin| current.is_some_and(|p| p.awards.contains(pin)))
            .cloned()
            .collect(),
        ratings: if own {
            ratings(&state)
        } else {
            told.ratings.clone()
        },
        format,
        seasons: journal.archive.seasons.clone(),
        season: journal.archive.selected.map(|id| {
            let page = current.and_then(|p| journal.archive.profile(p));
            (id, page.filter(|p| p.season.id == id).cloned())
        }),
        position: journal.archive.positions[0],
    };
    told.set_if_neq(next);
}

/// Opens the reader's own book: as the lobby's page where one is seen, and over
/// a room or a running game.
pub(crate) fn open_own(page: &mut Page, state: &mut LobbyState) {
    if home::takes_the_book(state) {
        state.read_book(Chapter::Overview);
    } else {
        page.open_own(state);
    }
}
