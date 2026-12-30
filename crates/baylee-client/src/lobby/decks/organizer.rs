//! Folders, tags and the collections that fill themselves: what the shelf can
//! be cut to, and what a deck is filed under.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::{lobby::DeckSummary, prefs::Preferences};
use shelf::labels::Labels;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Filing {
    pub editing: Option<String>,
    pub selected: Option<Group>,
    pub open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Group(usize),
    File(usize),
    Into(usize, usize),
    Save,
    Close,
}

impl Action {
    pub(in crate::lobby) fn press(self) -> Press {
        Press::Decks(DecksPress::Filing(self))
    }

    pub(super) fn handle(self, state: &mut LobbyState, prefs: &mut crate::prefs::Prefs) {
        if !state.reads(Chapter::Decks) || state.decks.tab != DecksTab::Mine {
            return;
        }
        match self {
            Self::Open => {
                close(state);
                state.decks.filing.open = !state.decks.filing.open;
            }
            Self::Group(index) => {
                let Some((group, _)) = groups(state, prefs.all()).into_iter().nth(index) else {
                    return;
                };
                let filing = &mut state.decks.filing;
                filing.selected = (filing.selected.as_ref() != Some(&group)).then_some(group);
                filing.open = false;
            }
            Self::File(index) => {
                let Some(deck) = state.lobby.decks().get(index) else {
                    return;
                };
                let labels = prefs
                    .all()
                    .deck_labels
                    .get(&deck.id)
                    .cloned()
                    .unwrap_or_default();
                state.decks.filing.editing = Some(deck.id.clone());
                state.decks.filing.open = false;
                state.lobby.set_field(Field::DeckFolder, &labels.folder);
                state
                    .lobby
                    .set_field(Field::DeckTags, &labels.tags.join(", "));
            }
            Self::Into(index, at) => {
                let Some(deck) = state.lobby.decks().get(index) else {
                    return;
                };
                let Some((group, _)) = groups(state, prefs.all()).into_iter().nth(at) else {
                    return;
                };
                let folder = match group {
                    Group::Folder(name) => name,
                    Group::Unfiled => String::new(),
                    _ => return,
                };
                let mut labels = prefs
                    .all()
                    .deck_labels
                    .get(&deck.id)
                    .cloned()
                    .unwrap_or_default();
                labels.folder = folder;
                write_labels(state, prefs, &deck.id, labels);
                state.decks.filing.open = false;
            }
            Self::Save => save(state, prefs),
            Self::Close => close(state),
        }
    }
}

pub(in crate::lobby) fn draft(state: &LobbyState) -> Option<Labels> {
    Labels::parse(
        state.lobby.field(Field::DeckFolder),
        state.lobby.field(Field::DeckTags),
    )
}

pub(in crate::lobby) fn save(state: &mut LobbyState, prefs: &mut crate::prefs::Prefs) {
    let (Some(id), Some(labels)) = (&state.decks.filing.editing, draft(state)) else {
        return;
    };
    write_labels(state, prefs, id, labels);
    close(state);
}

fn write_labels(state: &LobbyState, prefs: &mut crate::prefs::Prefs, id: &str, labels: Labels) {
    if state.lobby.decks().iter().any(|d| d.id == id) && state.lobby.staged_delete() != Some(id) {
        prefs.edit().edit_labels(id, |slot| {
            slot.folder = labels.folder;
            slot.tags = labels.tags;
        });
    }
}

pub(in crate::lobby) fn close(state: &mut LobbyState) {
    state.decks.filing.editing = None;
    state.lobby.set_field(Field::DeckFolder, "");
    state.lobby.set_field(Field::DeckTags, "");
    if matches!(state.lobby.focus(), Field::DeckFolder | Field::DeckTags) {
        state.lobby.park_caret();
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    Folder(String),
    Tag(String),
    Unfiled,
    Unplayed,
    Winning,
    Check,
    Variants,
}

impl Group {
    pub(in crate::lobby) fn title(&self, lang: Lang) -> String {
        match self {
            Self::Folder(name) => return name.clone(),
            Self::Tag(name) => return format!("#{name}"),
            Self::Unfiled => Phrase::ShelfUnfiled,
            Self::Unplayed => Phrase::ShelfUnplayed,
            Self::Winning => Phrase::ShelfWinning,
            Self::Check => Phrase::ShelfCheck,
            Self::Variants => Phrase::ShelfVariants,
        }
        .text(lang)
        .to_owned()
    }

    pub(super) fn accepts(&self, deck: &DeckSummary, prefs: &Preferences) -> bool {
        let label = prefs.deck_labels.get(&deck.id);
        match self {
            Self::Folder(name) => {
                label.is_some_and(|l| shelf::fold(&l.folder) == shelf::fold(name))
            }
            Self::Tag(name) => {
                label.is_some_and(|l| l.tags.iter().any(|t| shelf::fold(t) == shelf::fold(name)))
            }
            Self::Unfiled => label.is_none_or(|l| l.folder.is_empty()),
            Self::Unplayed => prefs.stats_for_deck(&deck.id).games_played == 0,
            Self::Winning => {
                let stats = prefs.stats_for_deck(&deck.id);
                stats.games_played >= 3 && stats.wins > stats.games_played / 2
            }
            Self::Check => {
                deck.unplayable > 0
                    || !deck.blocked.is_empty()
                    || deck.legality.standing == "illegal"
            }
            Self::Variants => !prefs.variants_for_deck(&deck.id).is_empty(),
        }
    }
}

/// Every folder, tag and collection, and how many decks each holds.
pub(in crate::lobby) fn groups(state: &LobbyState, prefs: &Preferences) -> Vec<(Group, u32)> {
    let mut groups = [
        Group::Unfiled,
        Group::Unplayed,
        Group::Winning,
        Group::Check,
        Group::Variants,
    ]
    .map(|group| (group, 0));
    let mut names = BTreeMap::new();
    for deck in state.lobby.decks() {
        if state.lobby.staged_delete() == Some(&deck.id) {
            continue;
        }
        for (group, count) in &mut groups {
            *count += u32::from(group.accepts(deck, prefs));
        }
        if let Some(labels) = prefs.deck_labels.get(&deck.id) {
            let mut add = |name: &str, tag: bool| {
                if name.is_empty() {
                    return;
                }
                let (_, count) = names.entry((tag, shelf::fold(name))).or_insert_with(|| {
                    (
                        if tag {
                            Group::Tag(name.into())
                        } else {
                            Group::Folder(name.into())
                        },
                        0,
                    )
                });
                *count += 1;
            };
            add(&labels.folder, false);
            for tag in &labels.tags {
                add(tag, true);
            }
        }
    }
    groups.into_iter().chain(names.into_values()).collect()
}
