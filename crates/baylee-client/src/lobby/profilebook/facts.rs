//! What the book says, as plain values.
//!
//! Every number is an `Option`: one this client does not know is left out
//! and never drawn as nought. What only the native account knows is told by
//! `lobby::ranked_profile` ([`Told`]); the rest is the lobby's own.

mod games;
mod shelf;

#[cfg(any(test, feature = "dev-control"))]
pub(crate) use games::{Calendar, Chair};
pub(crate) use games::{Line, Older, Recorded, Story, kept_as};
#[cfg(any(test, feature = "dev-control"))]
pub(super) use shelf::how_far;
pub(crate) use shelf::{Collection, Filing, Moving, Shelf, Shown, Written};

use crate::lobby::LobbyState;
use crate::lobby::header::{self, activity};
use crate::shellkit::header::Reach;
use baylee_account::player_replays::PlayerReplays;
use baylee_client_core::awards::Awards;
use baylee_client_core::deckled::Led;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::DeckSummary;
use baylee_client_core::lobby::home::News;
use baylee_client_core::lobby::profilebook::Chapter;
use baylee_client_core::lobby::profilebook::story::{Game, Seen};
use baylee_client_core::lobby::profilebook::visit::{Cover, SeasonPage};
use baylee_client_core::lobby::shelf::{DeckArt, format_label};
use baylee_client_core::lobby::strips::{self, Strip};
use baylee_client_core::ranks::Profile;
use baylee_client_core::ranks::api::{Award, Format, Id, Rank, Record, Season, Standing, Track};
use bevy::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Status {
    #[default]
    Ready,
    Reading,
    Failed,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Public {
    pub contact: Option<(String, bool)>,
    pub seasons: Vec<SeasonPage>,
    pub covers: Vec<Cover>,
    pub games: PlayerReplays,
    pub ranks: Status,
    pub decks: Status,
    pub history: Status,
    pub awards: Status,
    pub tape: Status,
    pub watching: Option<String>,
    pub reader: Option<String>,
}

/// Whose book it is, seen from this chair.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Whose {
    /// The reader's own.
    #[default]
    Own,
    /// Somebody else's: what a visitor may see.
    Other,
    /// Nobody's yet: a guest, or no connection.
    Nobody,
}

/// A ranked game this device saw confirmed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Played {
    /// UTC day for the ends of a public Elo curve.
    pub day: Option<i64>,
    pub format: Format,
    /// None for a draw.
    pub won: Option<bool>,
    pub elo: i32,
    pub delta: i32,
}

/// Records this device keeps over its confirmed games.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Best {
    pub elo: Option<i32>,
    pub gain: Option<i32>,
}

/// The games against AIs, counted on this device.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct Machines {
    pub wins: u32,
    pub games: u32,
    pub beaten: Vec<String>,
}

/// How a deck stands on the ladder.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct DeckRating {
    pub rank: Rank,
    pub elo: i32,
    pub placement_games: u8,
    /// Its games, where they are known.
    pub record: Option<Record>,
}

/// What Central knows of the player whose book is open.
#[derive(Clone, PartialEq, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // independent facts of one answer
pub(crate) struct Person {
    pub public: Public,
    /// The handle, or the account the book was opened by.
    pub key: String,
    pub profile: Option<Profile>,
    /// The awards; none where this Central has no such question, or has not
    /// answered yet.
    pub awards: Option<Awards>,
    /// A first answer is still out.
    pub reading: bool,
    /// The last answer failed.
    pub failed: bool,
    /// Central shows no such profile: it is kept private, or there is none.
    /// The two are one answer on purpose.
    pub closed: bool,
    /// Its awards were asked for, and none are shown.
    pub unawarded: bool,
}

/// The ranked games Central shows of a player, as far as they were read.
#[derive(Clone, PartialEq, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // independent facts of one list
pub(crate) struct Listed {
    /// Newest first.
    pub games: Vec<Game>,
    /// There are older ones.
    pub more: bool,
    /// A page of them is on its way.
    pub reading: bool,
    /// The last one asked for did not come.
    pub failed: bool,
    /// Central shows none of them to a visitor.
    pub closed: bool,
}

/// What `lobby::ranked_profile` tells the book, on devices that have it.
#[derive(Resource, Clone, PartialEq, Debug, Default)]
pub(crate) struct Told {
    pub bookmark: Option<usize>,
    /// The reader's own account.
    pub own: Person,
    /// The player whose book lies over the page, and whether it is the
    /// reader's own.
    pub over: Option<(Person, bool)>,
    /// What this device saw confirmed, with what names the replays.
    pub seen: Vec<Seen>,
    /// The reader's games at Central, and those of the player whose book lies
    /// over the page. None where this Central shows none.
    pub played: Option<Listed>,
    pub visited: Option<Listed>,
    pub games: Vec<Played>,
    pub best: Best,
    pub streak: Option<usize>,
    pub machines: Option<Machines>,
    pub pins: Vec<Award>,
    /// By the deck's id in the library.
    pub ratings: BTreeMap<String, DeckRating>,
    /// The format the ladder chapter shows.
    pub format: Option<Format>,
    pub seasons: Vec<Season>,
    /// An earlier season that was asked for, and its page once it is there.
    pub season: Option<(Id, Option<Profile>)>,
    pub position: Option<usize>,
    /// Today's sheet of games or look lies over the book.
    pub sheet: bool,
}

/// One of the player's decks, or the best one of a format.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Deck {
    pub prints: Vec<String>,
    pub last_day: Option<u32>,
    /// Its place in the library, for the presses.
    pub index: Option<usize>,
    pub name: String,
    pub format: String,
    /// Its cards, and the commanders beside them.
    pub size: Led,
    pub identity: String,
    pub art: Option<DeckArt>,
    pub rating: Option<DeckRating>,
    /// What this device counted with it.
    pub played: Option<Tally>,
}

/// Games of every kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Tally {
    pub games: u32,
    pub wins: u32,
    pub streak: Option<u32>,
}

/// Everything the book is written from.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Facts {
    pub switches: BTreeMap<String, bool>,
    pub whose: Whose,
    /// Whether a gateway answers.
    pub connected: bool,
    /// The handle the portrait is known by.
    pub handle: String,
    pub name: String,
    pub tag: Option<String>,
    /// The first month: year and month.
    pub since: Option<(i32, time::Month)>,
    pub person: Person,
    pub tally: Option<Tally>,
    pub games: Vec<Played>,
    pub best: Best,
    pub machines: Option<Machines>,
    pub pins: Vec<Award>,
    pub decks: Vec<Deck>,
    /// The ids of the library's decks in its order, which the places in the
    /// presses mean.
    pub library: Vec<String>,
    /// The deck of the next game, among them.
    pub next: Option<usize>,
    /// What waits, in words.
    pub waits: Option<String>,
    /// What the way back to it is called.
    pub back: Option<String>,
    pub news: Option<String>,
    pub format: Option<Format>,
    pub seasons: Vec<Season>,
    pub season: Option<(Id, Option<Profile>)>,
    pub position: Option<usize>,
    /// The book lies over a room or a game: it is read, and nothing in it
    /// leads away from there.
    pub aside: bool,
    /// The Decks and the Games chapters of the reader's own, and a visitor's
    /// games.
    pub shelf: Shelf,
    pub story: Story,
}

impl Facts {
    /// Whether the reader owns it.
    pub fn own(&self) -> bool {
        self.whose == Whose::Own
    }

    /// The best rank this player holds.
    pub fn standing(&self) -> Option<&Standing> {
        self.person.profile.as_ref()?.best_standing()
    }

    /// The format the ladder chapter opens on: the one chosen, else the one
    /// played most.
    pub fn format(&self) -> Format {
        self.format
            .or_else(|| {
                let of = self.person.profile.as_ref()?;
                of.formats
                    .iter()
                    .filter(|s| s.track == Track::Player)
                    .max_by_key(|s| (s.games, s.career.games))
                    .map(|s| s.format)
            })
            .unwrap_or(Format::Standard)
    }

    /// The Elo after each of the last games of a format, the latest last.
    pub fn curve(&self, format: Format, most: usize) -> Vec<i32> {
        let mut line: Vec<i32> = self
            .games
            .iter()
            .rev()
            .filter(|g| g.format == format)
            .take(most)
            .map(|g| g.elo)
            .collect();
        line.reverse();
        line
    }
}

/// What is pointed at in the lists, by what it is known by: it stays pointed at
/// wherever the filters and the order put it.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct Pointed {
    deck: Option<String>,
    game: Option<String>,
}

impl Pointed {
    /// Where it stands in this chapter's list.
    pub fn find(&self, facts: &Facts, chapter: Chapter) -> Option<usize> {
        match chapter {
            Chapter::Decks => {
                let id = self.deck.as_deref()?;
                if facts.whose == Whose::Other {
                    id.parse::<usize>()
                        .ok()
                        .filter(|at| *at < facts.decks.len())
                } else {
                    facts.shelf.decks.iter().position(|deck| deck.id == id)
                }
            }
            Chapter::Games => {
                let key = self.game.as_deref()?;
                facts.story.games.iter().position(|game| game.key == key)
            }
            _ => None,
        }
    }

    /// Points at an entry of this chapter's list.
    pub fn at(&mut self, facts: &Facts, chapter: Chapter, at: usize) {
        match chapter {
            Chapter::Decks if facts.whose == Whose::Other => {
                self.deck = facts.decks.get(at).map(|_| at.to_string());
            }
            Chapter::Decks => self.deck = facts.shelf.decks.get(at).map(|deck| deck.id.clone()),
            Chapter::Games => self.game = facts.story.games.get(at).map(|game| game.key.clone()),
            _ => {}
        }
    }
}

/// The month an account began, from its id: a version 7 id starts with its
/// time in milliseconds. Any other id says nothing.
pub(crate) fn since(account: Id) -> Option<(i32, time::Month)> {
    let id = uuid::Uuid::from_bytes(account);
    if id.get_version_num() != 7 {
        return None;
    }
    let (seconds, _) = id.get_timestamp()?.to_unix();
    let day = time::OffsetDateTime::from_unix_timestamp(i64::try_from(seconds).ok()?).ok()?;
    // An id made up for a test or an import may carry any time.
    (2024..2200)
        .contains(&day.year())
        .then(|| (day.year(), day.month()))
}

/// The games of every deck together, as this device counted them.
fn tally(prefs: Option<&crate::prefs::Prefs>) -> Option<Tally> {
    let mut all = Tally::default();
    for deck in prefs?.all().deck_stats.values() {
        let deck = counted(*deck);
        all.games = all.games.saturating_add(deck.games);
        all.wins = all.wins.saturating_add(deck.wins);
        all.streak = all.streak.max(deck.streak);
    }
    (all.games > 0).then_some(all)
}

fn counted(deck: baylee_client_core::prefs::DeckPlayStats) -> Tally {
    Tally {
        games: deck.games_played,
        wins: deck.wins.min(deck.games_played),
        streak: Some(deck.best_streak),
    }
}

fn deck(
    index: usize,
    deck: &DeckSummary,
    state: &LobbyState,
    told: &Told,
    prefs: Option<&crate::prefs::Prefs>,
) -> Deck {
    Deck {
        prints: Vec::new(),
        last_day: None,
        index: Some(index),
        name: deck.name.clone(),
        format: format_label(state.lobby.lang(), &deck.format),
        size: deck.led(),
        identity: deck.identity.clone(),
        art: deck.art(),
        rating: told.ratings.get(&deck.id).copied(),
        played: prefs
            .and_then(|prefs| prefs.all().deck_stats.get(&deck.id))
            .map(|stats| counted(*stats))
            .filter(|tally| tally.games > 0),
    }
}

/// Splits a handle into its name and the number behind it.
fn split(handle: &str) -> (String, Option<String>) {
    handle
        .rsplit_once('#')
        .map_or((handle.trim().to_owned(), None), |(name, tag)| {
            (name.trim().to_owned(), Some(format!("#{tag}")))
        })
}

/// Only a cover can put a deck on a visitor's shelf.
pub(super) fn published(public: &Public, lang: Lang) -> Vec<Deck> {
    public
        .covers
        .iter()
        .map(|cover| Deck {
            name: cover.name.clone(),
            format: format_label(lang, &cover.format),
            prints: cover.prints.clone(),
            last_day: cover.last_played,
            identity: cover.identity.clone(),
            rating: cover.standing(&public.seasons).map(|s| DeckRating {
                rank: s.rank,
                elo: s.elo,
                placement_games: s.placement_games,
                record: Some(Record {
                    games: s.games,
                    wins: s.wins,
                    losses: s.losses,
                    draws: s.draws,
                }),
            }),
            ..Deck::default()
        })
        .collect()
}

/// The two long lists of the own book: which of them are read, or have to be.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Lists {
    pub decks: bool,
    pub games: bool,
}

impl Lists {
    pub const ALL: Self = Self {
        decks: true,
        games: true,
    };
}

/// What another player's book says: only what Central shows of them.
fn visited(person: &Person, told: &Told, lang: Lang) -> Facts {
    let (name, tag) = if person.key.starts_with('@') {
        (Phrase::RankedUnnamed.text(lang).to_owned(), None)
    } else {
        split(&person.key)
    };
    Facts {
        whose: Whose::Other,
        connected: true,
        handle: person.key.clone(),
        name,
        tag,
        since: person.profile.as_ref().and_then(|p| since(p.account)),
        decks: published(&person.public, lang),
        games: told
            .visited
            .iter()
            .flat_map(|v| v.games.iter().rev())
            .filter(|g| {
                person
                    .profile
                    .as_ref()
                    .is_some_and(|p| p.season.name == g.season)
            })
            .map(|g| Played {
                day: Some(g.day),
                format: g.format,
                elo: g.elo,
                delta: g.delta,
                won: None,
            })
            .collect(),
        person: person.clone(),
        story: games::visited(told.visited.as_ref(), lang),
        ..Facts::default()
    }
}

/// Reads the book of whoever it was opened for. A long list that is not among
/// those asked for stays as it `was`.
pub(crate) fn gather(
    state: &LobbyState,
    told: &Told,
    prefs: Option<&crate::prefs::Prefs>,
    version: Option<&str>,
    (lists, was): (Lists, &Facts),
) -> Facts {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let over = told.over.as_ref();
    if let Some((person, false)) = over {
        return visited(person, told, lang);
    }
    let back = strips::strip(lobby).map(|_| {
        crate::lobby::header::return_words(state)
            .text(lang)
            .to_owned()
    });
    let waits = strips::strip(lobby).map(|strip| {
        match strip {
            Strip::Playing { .. } => News::Game,
            Strip::Seated { .. } => News::Table,
        }
        .text(lang)
    });
    let decks: Vec<Deck> = lobby
        .decks()
        .iter()
        .enumerate()
        .map(|(at, d)| deck(at, d, state, told, prefs))
        .collect();
    let next = lobby
        .next_deck()
        .and_then(|next| lobby.decks().iter().position(|d| d.id == next.id));
    let news = version.map(|version| News::Version(version.into()).text(lang));
    let library = lobby.decks().iter().map(|deck| deck.id.clone()).collect();
    let shelf = if lists.decks {
        shelf::gather(state, told, prefs)
    } else {
        was.shelf.clone()
    };
    let story = if lists.games {
        games::own(state, told)
    } else {
        was.story.clone()
    };
    let connected = !lobby.offline() && activity::reach(state) != Reach::Offline;
    if !connected || lobby.guest() {
        return Facts {
            whose: Whose::Nobody,
            connected,
            name: Phrase::HomeGuest.text(lang).into(),
            tag: (!connected).then(|| Phrase::HomeNotConnected.text(lang).into()),
            tally: tally(prefs),
            decks,
            library,
            next,
            waits,
            back,
            news,
            shelf,
            story,
            ..Facts::default()
        };
    }
    let handle = header::handle(state).unwrap_or_default();
    let (name, tag) = split(&handle);
    let person = &told.own;
    Facts {
        whose: Whose::Own,
        switches: prefs.map_or_default(|p| p.all().profile_covers.clone()),
        connected,
        handle,
        name,
        tag,
        since: person.profile.as_ref().and_then(|p| since(p.account)),
        person: person.clone(),
        tally: tally(prefs),
        games: told.games.clone(),
        best: told.best,
        machines: told.machines.clone(),
        pins: told.pins.clone(),
        decks,
        library,
        next,
        waits,
        back,
        news,
        format: told.format,
        seasons: told.seasons.clone(),
        season: told.season.clone(),
        position: told.position,
        aside: over.is_some(),
        shelf,
        story,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_version_seven_id_says_when_an_account_began() {
        let at = uuid::Uuid::parse_str("01958c3a-6c00-7000-8000-000000000001").expect("an id");
        let (year, month) = since(at.into_bytes()).expect("a month");
        assert_eq!((year, month), (2025, time::Month::March));
        let four = uuid::Uuid::parse_str("01958c3a-6c00-4000-8000-000000000001").expect("an id");
        assert_eq!(since(four.into_bytes()), None);
        // Version 7 in form, with a time nobody can have joined at.
        let old = uuid::Uuid::parse_str("00000000-0001-7000-8000-000000000001").expect("an id");
        assert_eq!(since(old.into_bytes()), None);
        assert_eq!(since([1; 16]), None);
    }

    #[test]
    fn a_curve_keeps_the_last_games_of_one_format_in_order() {
        let game = |format, elo| Played {
            day: None,
            format,
            won: Some(true),
            elo,
            delta: 1,
        };
        let facts = Facts {
            games: vec![
                game(Format::Standard, 1),
                game(Format::Commander, 9),
                game(Format::Standard, 2),
                game(Format::Standard, 3),
            ],
            ..Facts::default()
        };
        assert_eq!(facts.curve(Format::Standard, 2), [2, 3]);
        assert_eq!(facts.curve(Format::Highlander, 2), Vec::<i32>::new());
    }
}
