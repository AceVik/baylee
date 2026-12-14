//! Filing lives inside the shelf scroller. A long list of tags never pushes
//! the last tile or the controls out of reach on a landscape phone.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::glyph;
use baylee_client_core::{lobby::DeckSummary, prefs::Preferences};
use shelf::labels::Labels;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

const FOLDER: char = '\u{f07c}';
const TAG: char = '\u{f02b}';
const PAGE: usize = 10;

/// Keep common actions a single tap away. The overflow list still exposes
/// their full captions for keyboard users.
pub(super) fn actions(
    c: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    index: usize,
    order: usize,
) -> Vec<Entity> {
    let lang = kit.lang();
    let mut out = Vec::new();
    for (icon, label, action) in [
        (FOLDER, Phrase::ShelfManage, Action::File(index).press()),
        (
            '\u{f0c5}',
            Phrase::DecksDuplicate,
            Press::Decks(DecksPress::Duplicate(index)),
        ),
        (
            '\u{f1da}',
            Phrase::DecksHistory,
            Press::Decks(DecksPress::History(index)),
        ),
    ] {
        if label == Phrase::DecksHistory && !state.can_use_deck_history() {
            continue;
        }
        let button = parts::icon_button(c, kit, icon, action);
        c.entity(button)
            .insert(super::hint::HoverHint(label.text(lang).into()));
        out.push(button);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = order;
    #[cfg(not(target_arch = "wasm32"))]
    if state.has_central_account()
        && let Ok(id) = uuid::Uuid::parse_str(&state.lobby.decks()[index].id)
    {
        let open = crate::lobby::deck_appearance::OpenShelf(id);
        let button = parts::icon_button(c, kit, '\u{f53f}', open);
        orders::item(c, button, &orders::DECKS, "appearance", order);
        c.entity(button).insert(super::hint::HoverHint(
            Phrase::DeckAppearance.text(lang).into(),
        ));
        out.push(button);
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Filing {
    pub editing: Option<String>,
    pub selected: Option<Group>,
    open: bool,
    page: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Group(usize),
    Page(usize),
    File(usize),
    Save,
    Close,
    Reset,
}

impl Action {
    fn press(self) -> Press {
        Press::Decks(DecksPress::Filing(self))
    }

    pub(super) fn handle(self, state: &mut LobbyState, prefs: &mut crate::prefs::Prefs) {
        if state.hub != Hub::Decks || state.decks.tab != DecksTab::Mine {
            return;
        }
        match self {
            Self::Open => {
                close(state);
                state.decks.filing.open = !state.decks.filing.open;
            }
            Self::Page(n) => state.decks.filing.page = n,
            Self::Group(index) => {
                let Some((group, _)) = groups(state, prefs.all()).into_iter().nth(index) else {
                    return;
                };
                let filing = &mut state.decks.filing;
                filing.selected = (filing.selected.as_ref() != Some(&group)).then_some(group);
                filing.open = false;
            }
            Self::Reset => state.decks.filing.selected = None,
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
            Self::Save => save(state, prefs),
            Self::Close => close(state),
        }
    }
}

fn draft(state: &LobbyState) -> Option<Labels> {
    Labels::parse(
        state.lobby.field(Field::DeckFolder),
        state.lobby.field(Field::DeckTags),
    )
}

pub(in crate::lobby) fn save(state: &mut LobbyState, prefs: &mut crate::prefs::Prefs) {
    let (Some(id), Some(labels)) = (&state.decks.filing.editing, draft(state)) else {
        return;
    };
    if state.lobby.decks().iter().any(|d| d.id == *id) && state.lobby.staged_delete() != Some(id) {
        prefs.edit().edit_labels(id, |slot| {
            slot.folder = labels.folder;
            slot.tags = labels.tags;
        });
    }
    close(state);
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
    fn title(&self, lang: Lang) -> String {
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

fn groups(state: &LobbyState, prefs: &Preferences) -> Vec<(Group, u32)> {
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

pub(super) fn opener(c: &mut Commands, row: Entity, kit: Kit, state: &LobbyState) {
    let ui = &state.decks.filing;
    let title = ui.selected.as_ref().map_or_else(
        || Phrase::ShelfCollections.text(kit.lang()).to_owned(),
        |g| g.title(kit.lang()),
    );
    let open = if kit.m.frame == ShellFrame::Phone {
        parts::icon_button(c, kit, FOLDER, Action::Open.press())
    } else {
        quick_filter_pill(
            c,
            kit,
            Some(FOLDER),
            &shortened(&title, 21),
            ui.open || ui.selected.is_some(),
            Action::Open.press(),
        )
    };
    c.entity(open).insert(super::hint::HoverHint(title));
    orders::stop(c, open, &orders::DECKS, "collections");
    c.entity(row).add_child(open);
}

pub(super) fn panel(
    c: &mut Commands,
    scroll: Entity,
    state: &LobbyState,
    prefs: &Preferences,
    kit: Kit,
) {
    let ui = &state.decks.filing;
    if let Some(id) = &ui.editing
        && let Some(deck) = state.lobby.decks().iter().find(|deck| deck.id == *id)
    {
        editor(c, scroll, kit, state, deck);
    } else if ui.open {
        let list = groups(state, prefs);
        let row = parts::row(c, kit, true);
        let page = ui.page.min(list.len().saturating_sub(1) / PAGE);
        if page > 0 {
            let prev =
                parts::icon_button(c, kit, glyph::ARROW_LEFT, Action::Page(page - 1).press());
            orders::item(c, prev, &orders::DECKS, "collection-filter", 0);
            c.entity(row).add_child(prev);
        }
        for (i, (group, n)) in list.iter().enumerate().skip(page * PAGE).take(PAGE) {
            let text = group.title(kit.lang());
            let chip = controls::chip(
                c,
                kit,
                &shortened(&text, 24),
                ui.selected.as_ref() == Some(group),
                Some(*n),
                false,
                Action::Group(i).press(),
            );
            c.entity(chip).insert(super::hint::HoverHint(text));
            orders::item(c, chip, &orders::DECKS, "collection-filter", i % PAGE + 1);
            c.entity(row).add_child(chip);
        }
        if list.len() > (page + 1) * PAGE {
            let next =
                parts::icon_button(c, kit, glyph::ARROW_RIGHT, Action::Page(page + 1).press());
            orders::item(c, next, &orders::DECKS, "collection-filter", PAGE + 1);
            c.entity(row).add_child(next);
        }
        c.entity(scroll).add_child(row);
    } else if let Some(active) = &ui.selected
        && kit.m.frame == ShellFrame::Phone
    {
        let row = parts::row(c, kit, false);
        let clear = controls::chip(
            c,
            kit,
            &active.title(kit.lang()),
            true,
            None,
            true,
            Action::Reset.press(),
        );
        orders::item(c, clear, &orders::DECKS, "collection-filter", 0);
        c.entity(row).add_child(clear);
        c.entity(scroll).add_child(row);
    }
}

fn editor(c: &mut Commands, scroll: Entity, kit: Kit, state: &LobbyState, deck: &DeckSummary) {
    let lang = kit.lang();
    let row = parts::row(c, kit, true);
    let title = parts::marked_line(
        c,
        kit,
        FOLDER,
        &shortened(&deck.name, 24),
        kit.m.text,
        tokens::GOLD,
    );
    c.entity(row).add_child(title);
    for (field, icon, prompt, stop) in [
        (Field::DeckFolder, FOLDER, Phrase::ShelfFolder, "folder"),
        (Field::DeckTags, TAG, Phrase::ShelfTags, "tags"),
    ] {
        let container = c
            .spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: kit.m.px(220.0),
                    min_width: kit.m.px(165.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let input = super::field::text_field_hinted(
            c,
            kit.fonts,
            super::front::faces::field_metrics(kit),
            "",
            &FieldLook {
                buffer: state.lobby.buffer(field),
                focused: state.lobby.focus() == field && state.lobby.typing_here(),
                mask: None,
                press: Press::Shared(SharedPress::Focus(field)),
                lead: Some(icon),
                hint: Some(prompt.text(lang)),
                tail: None,
            },
            None,
            None,
        );
        orders::field(c, input, &orders::DECKS, stop);
        c.entity(container).add_child(input);
        c.entity(row).add_child(container);
    }
    let valid = draft(state).is_some();
    let save = controls::button_with_icon(
        c,
        kit,
        glyph::CHECK,
        Phrase::BuildSave.text(lang),
        Weight::Primary,
        if valid {
            Live::Yes
        } else {
            Live::No(Phrase::ShelfLimits.text(lang))
        },
        None,
        Action::Save.press(),
    );
    let cancel = parts::icon_button(c, kit, glyph::CLOSE, Action::Close.press());
    orders::stop(c, save, &orders::DECKS, "file-save");
    orders::stop(c, cancel, &orders::DECKS, "file-cancel");
    c.entity(cancel)
        .insert(super::hint::HoverHint(Phrase::ShellClose.text(lang).into()));
    c.entity(row).add_children(&[save, cancel]);
    c.entity(scroll).add_child(row);
    if !valid {
        let reason = parts::line(
            c,
            kit,
            Phrase::ShelfLimits.text(lang),
            kit.m.small,
            tokens::GOLD,
        );
        c.entity(scroll).add_child(reason);
    }
}
