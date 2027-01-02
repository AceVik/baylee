//! The player's decks and the published ones, as the Decks chapter writes
//! them: what the filters leave, in the shelf's order, and in words.

use super::{Deck, Told};
use crate::lobby::decks::{DecksTab, filtered_house_indices, filtered_mine_indices, organizer};
use crate::lobby::{Field, LobbyState, Press, parts};
use crate::prefs::Prefs;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::DeckSummary;
use baylee_client_core::lobby::library::HouseDeck;
use baylee_client_core::lobby::shelf::labels::Banner;
use baylee_client_core::lobby::shelf::{self, Sort};
use baylee_client_core::prefs::DeckPlayStats;
use baylee_client_core::textbuf::TextBuffer;
use uuid::Uuid;

/// A line somebody writes on.
#[derive(Clone, Debug, Default)]
pub(crate) struct Written {
    pub text: TextBuffer,
    /// Whether the caret stands in it.
    pub here: bool,
}

impl Written {
    pub(super) fn read(state: &LobbyState, field: Field) -> Self {
        Self {
            text: state.lobby.buffer(field).clone(),
            here: state.lobby.focus() == field && state.lobby.typing_here(),
        }
    }
}

/// The field redraws its own letters while somebody types, so new ones are no
/// reason to write the page again: only that there are any at all.
impl PartialEq for Written {
    fn eq(&self, other: &Self) -> bool {
        self.here == other.here && self.text.text().is_empty() == other.text.text().is_empty()
    }
}

/// How the move of an account's older decks stands.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Moving {
    /// What it does, or how far it is. None while nobody asked for it.
    pub says: Option<String>,
    /// The gateway it would read from.
    pub origin: Option<String>,
    /// What can be pressed.
    pub ways: Vec<(Phrase, Press)>,
}

/// One deck of the shelf, with everything its page says of it.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Shown {
    pub deck: Deck,
    /// Its id in the library.
    pub id: String,
    pub starred: bool,
    /// Its commanders, else the card it is known by.
    pub led_by: Option<String>,
    /// How many cards, and when it was saved.
    pub size: String,
    /// What it plays like.
    pub style: Option<&'static str>,
    /// What keeps it from being played as it is.
    pub notices: Vec<String>,
    /// How many of its cards no game takes yet, which the first of them says.
    pub waits: usize,
    /// Whether one of those can still be written.
    pub soon: bool,
    /// Its variants, its folder and its tags.
    pub filed: Vec<String>,
    /// How far it has come with the games played with it, and what that
    /// takes.
    pub step: Option<(String, String)>,
    /// Nobody has played it on this device.
    pub unplayed: bool,
    /// What a published deck is for.
    pub about: String,
    /// The sleeve or playmat its owner laid behind it.
    pub banner: Option<Banner>,
    /// Whether it can wear a sleeve and a playmat.
    pub wears: Option<Uuid>,
}

/// A deck being filed.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Filing {
    /// Its id.
    pub deck: String,
    pub folder: Written,
    pub tags: Written,
    /// Whether what is written can be kept.
    pub fits: bool,
}

/// A folder, a tag or a collection that fills itself: its name, how many
/// decks it holds, and whether it is the one looked into.
pub(crate) type Collection = (String, u32, bool);

/// The shelf.
#[derive(Clone, PartialEq, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // each is a fact of its own
pub(crate) struct Shelf {
    /// The published decks rather than the player's own.
    pub house: bool,
    pub decks: Vec<Shown>,
    /// How many there are without the filters.
    pub total: usize,
    pub search: Written,
    /// The format shown, and every one that occurs, by their places in
    /// `DECK_FORMATS`.
    pub format: Option<u8>,
    pub formats: Vec<u8>,
    pub colours: u8,
    pub starred: bool,
    pub playable: bool,
    pub sort: Sort,
    /// Whether a filter or the search is on.
    pub filtered: bool,
    /// The collection looked into.
    pub inside: Option<String>,
    /// All of them, while they are listed.
    pub collections: Option<Vec<Collection>>,
    pub filing: Option<Filing>,
    /// A deck was taken away and can still be brought back. Until then no
    /// other can be deleted.
    pub undoing: bool,
    /// The library is being read.
    pub reading: bool,
    /// Why it could not be.
    pub failed: Option<String>,
    /// Whether earlier versions of a deck can be read.
    pub history: bool,
    pub moving: Option<Moving>,
    /// Whether this page of a browser says where the decks are kept.
    pub web: bool,
}

fn led_by(commanders: &[String], signature: Option<&str>) -> Option<String> {
    if commanders.is_empty() {
        signature.map(str::to_owned)
    } else {
        Some(commanders.join(" & "))
    }
}

/// How far a deck has come, and what the next step takes.
pub(in crate::lobby::profilebook) fn how_far(stats: DeckPlayStats, lang: Lang) -> (String, String) {
    let step = stats.rank_tier();
    let mut far = vec![
        Phrase::DecksRankStep.fill(lang, &[&step.level().to_string()]),
        step.title(lang).to_owned(),
    ];
    if stats.best_streak >= 2 {
        far.push(Phrase::DecksStreak.fill(lang, &[&stats.best_streak.to_string()]));
    }
    (far.join(" \u{b7} "), step.tooltip(stats, lang))
}

fn mine(at: usize, deck: &DeckSummary, state: &LobbyState, told: &Told, kept: &Prefs) -> Shown {
    let lang = state.lobby.lang();
    let prefs = kept.all();
    let stats = prefs.stats_for_deck(&deck.id);
    let labels = prefs.deck_labels.get(&deck.id);
    // The first badge is the format, which stands in a place of its own.
    let notices = shelf::badges(lang, deck, false).into_iter().skip(1);
    let variants = prefs.variants_for_deck(&deck.id).len();
    let mut filed = Vec::new();
    if variants > 0 {
        filed.push(Phrase::DecksVariantsBadge.fill(lang, &[&variants.to_string()]));
    }
    if let Some(labels) = labels {
        filed.extend(Some(labels.folder.clone()).filter(|name| !name.is_empty()));
        filed.extend(labels.tags.iter().map(|tag| format!("#{tag}")));
    }
    Shown {
        deck: super::deck(at, deck, state, told, Some(kept)),
        id: deck.id.clone(),
        starred: prefs.favourite(&deck.id),
        led_by: led_by(
            &deck.commanders,
            deck.signature.as_ref().map(|card| card.name.as_str()),
        ),
        size: shelf::meta_line(lang, deck, parts::now_secs()),
        style: deck
            .style
            .and_then(shelf::portrait::Style::label)
            .map(|style| style.text(lang)),
        notices: notices.collect(),
        waits: usize::try_from(deck.unplayable).unwrap_or(usize::MAX),
        soon: crate::lobby::preview::any_comes(&deck.missing),
        filed,
        step: Some(how_far(stats, lang)),
        unplayed: stats.games_played == 0,
        about: String::new(),
        banner: labels.and_then(|labels| labels.banner),
        wears: state
            .has_central_account()
            .then(|| Uuid::parse_str(&deck.id).ok())
            .flatten(),
    }
}

fn published(at: usize, deck: &HouseDeck, state: &LobbyState) -> Shown {
    let lang = state.lobby.lang();
    let side = u32::try_from(deck.sideboard).unwrap_or(u32::MAX);
    let unplayable = usize::try_from(deck.unplayable).unwrap_or(usize::MAX);
    let notices = (unplayable > 0)
        .then(|| Phrase::DecksUnplayable.fill_count(lang, unplayable, &[]))
        .into_iter()
        .chain(shelf::blocked_badge(lang, &deck.blocked));
    Shown {
        deck: Deck {
            index: Some(at),
            name: deck.name.clone(),
            format: shelf::format_label(lang, &deck.format),
            size: deck.led(),
            identity: deck.identity.clone(),
            art: deck.art(),
            ..Deck::default()
        },
        id: deck.id.clone(),
        led_by: led_by(
            &deck.commanders,
            deck.signature.as_ref().map(|card| card.name.as_str()),
        ),
        size: deck.led().with_side(lang, side),
        notices: notices.collect(),
        waits: unplayable,
        about: deck.description.clone(),
        ..Shown::default()
    }
}

/// The formats these decks are for, and the one asked for.
fn formats<'a>(decks: impl Iterator<Item = &'a str>, asked: Option<u8>) -> Vec<u8> {
    let decks: std::collections::BTreeSet<String> = decks.map(str::to_ascii_lowercase).collect();
    (0u8..)
        .zip(crate::lobby::decks::DECK_FORMATS)
        .filter(|(at, (format, _))| Some(*at) == asked || decks.contains(*format))
        .map(|(at, _)| at)
        .collect()
}

/// Reads the shelf.
pub(super) fn gather(state: &LobbyState, told: &Told, prefs: Option<&Prefs>) -> Shelf {
    let lobby = &state.lobby;
    let (ui, library) = (&state.decks, lobby.library());
    let house = ui.tab == DecksTab::House;
    let hidden = usize::from(lobby.staged_delete().is_some());
    let (decks, total, formats) = if house {
        let decks = filtered_house_indices(state)
            .into_iter()
            .map(|at| published(at, &library.house[at], state));
        let all = library.house.iter().map(|deck| deck.format.as_str());
        (
            decks.collect(),
            library.house.len(),
            formats(all, ui.format),
        )
    } else if let Some(prefs) = prefs {
        let decks = filtered_mine_indices(state, prefs.all())
            .into_iter()
            .map(|at| mine(at, &lobby.decks()[at], state, told, prefs));
        let all = lobby.decks().iter().map(|deck| deck.format.as_str());
        (
            decks.collect(),
            lobby.decks().len().saturating_sub(hidden),
            formats(all, ui.format),
        )
    } else {
        (Vec::new(), 0, Vec::new())
    };
    let lang = lobby.lang();
    let filing = &ui.filing;
    Shelf {
        house,
        decks,
        total,
        search: Written::read(state, Field::DeckSearch),
        format: ui.format,
        formats,
        colours: ui.colors,
        starred: ui.favourites_only,
        playable: ui.playable_only,
        sort: ui.sort,
        filtered: ui.has_active_filters() || !lobby.field(Field::DeckSearch).trim().is_empty(),
        inside: filing.selected.as_ref().map(|group| group.title(lang)),
        collections: prefs.filter(|_| filing.open && !house).map(|prefs| {
            organizer::groups(state, prefs.all())
                .into_iter()
                .map(|(group, n)| {
                    let looked_into = filing.selected.as_ref() == Some(&group);
                    (group.title(lang), n, looked_into)
                })
                .collect()
        }),
        filing: filing.editing.clone().map(|deck| Filing {
            deck,
            folder: Written::read(state, Field::DeckFolder),
            tags: Written::read(state, Field::DeckTags),
            fits: organizer::draft(state).is_some(),
        }),
        undoing: lobby.staged_delete().is_some(),
        reading: library.loading,
        failed: library.error.clone(),
        history: state.can_use_deck_history(),
        moving: state
            .has_central_account()
            .then(|| crate::lobby::decks::migration::words(state)),
        web: !crate::lobby::central::here() && lobby.central_bound(),
    }
}
