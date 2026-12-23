//! A card type the table's permanents gained together, said once at its
//! middle (report 01a280a4).
//!
//! Under a Mycosynth Lattice every permanent carried "Now: Artifact
//! Creature — …" beside its print, and the owner found the table buried
//! ("Das mit den Infotexten müssen wir grundlegend eleganter hin kriegen").
//! The one fact is said once, on a capsule of the client's glass beside the
//! dial — the table's common ground — with the layers' mark and the
//! permanent that does it: "Now also Artifact: every permanent · Mycosynth
//! Lattice". A permanent whose whole change that is says nothing of it on
//! its own label; where the notice covers only some permanents, each of
//! them wears a short "+Artifact"; a hovered permanent, and every one while
//! the reading key is held, says its whole line again; and a change
//! particular to one card keeps its own label as before. What is shared is
//! decided by `baylee_client_core::typechange`; this draws it, and
//! `chosen_type::sync` places it, beside the dial and clear of every print,
//! label and standing panel, as it places the labels. The hover preview
//! passes over it rather than move it; a notice with no place at all says
//! nothing, and its permanents say their own lines again.

use super::{UiFonts, glyph, icon_tf, palette, tf};
use baylee_client_core::{
    Lang,
    i18n::Phrase,
    type_names,
    typechange::{Shared, TypeChanges},
};
use baylee_core::types::TypeSet;
use bevy::prelude::*;

/// One notice, the `index`-th of the table's shared changes, with the words
/// it last measured and their size.
#[derive(Component)]
pub struct TypeNotice {
    pub(super) index: usize,
    pub(super) measured: (String, Vec2),
}

/// The words inside a [`TypeNotice`].
#[derive(Component)]
pub struct NoticeWords;

/// The card types `types` in the player's language, in printed order and
/// joined as a type line joins two (`type_names`).
#[must_use]
pub fn type_words(types: TypeSet, lang: Lang) -> String {
    types
        .words()
        .map(|word| type_names::name(word, lang))
        .collect::<Vec<_>>()
        .join(", ")
}

/// What the notice for `shared` says: the types, who gained them, and the
/// permanents that make it so, named as the table names them.
#[must_use]
pub fn notice_words(view: &baylee_view::PlayerView, shared: &Shared, lang: Lang) -> String {
    let types = type_words(shared.gained, lang);
    let what = if shared.everyone {
        Phrase::HudSharedTypesAll.fill(lang, &[&types])
    } else {
        Phrase::HudSharedTypesSome.fill_count(lang, shared.objects.len(), &[&types])
    };
    let mut from: Vec<String> = Vec::new();
    for name in shared
        .sources
        .iter()
        .filter_map(|id| view.object(*id))
        .map(|o| o.name.to_string())
        .filter(|name| !name.is_empty())
    {
        if !from.contains(&name) {
            from.push(name);
        }
    }
    if from.is_empty() {
        what
    } else {
        format!("{what} · {}", from.join(", "))
    }
}

/// Every notice the table's changes want, in order.
#[must_use]
pub fn wanted(
    view: Option<&baylee_view::PlayerView>,
    changes: &TypeChanges,
    lang: Lang,
) -> Vec<String> {
    view.map_or_else(Vec::new, |view| {
        changes
            .shared
            .iter()
            .map(|shared| notice_words(view, shared, lang))
            .collect()
    })
}

/// A notice's size before it was ever laid out, in UI pixels.
#[must_use]
pub fn estimated_size(words: &str) -> Vec2 {
    Vec2::new(
        words.chars().count() as f32 * 6.9 * super::UI_SCALE + 14.0 * super::UI_SCALE + 32.0,
        24.0 * super::UI_SCALE,
    )
}

/// Stands a notice up at `at` (hidden where it has no place yet).
pub fn spawn(
    commands: &mut Commands,
    fonts: &UiFonts,
    index: usize,
    words: String,
    at: Option<Vec2>,
) {
    let mut node = Node {
        position_type: PositionType::Absolute,
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(6),
        padding: UiRect::axes(px(10), px(3)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(12)),
        ..default()
    };
    if let Some(at) = at {
        node.left = px(at.x);
        node.top = px(at.y);
    }
    commands.spawn((
        TypeNotice {
            index,
            measured: (String::new(), Vec2::ZERO),
        },
        super::DetachedHud,
        node,
        crate::shellkit::glass::pane_of(
            &crate::shellkit::look::DUSK,
            crate::shellkit::glass::Density::Reading,
        ),
        Pickable::IGNORE,
        GlobalZIndex(-1),
        if at.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        children![
            (
                Text::new(glyph::LAYERS.to_string()),
                icon_tf(fonts, 11.0),
                TextColor(palette::CANDLE),
                Pickable::IGNORE,
            ),
            (
                NoticeWords,
                Text::new(words),
                TextLayout::no_wrap(),
                tf(fonts, 13.0),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE,
            ),
        ],
    ));
}
