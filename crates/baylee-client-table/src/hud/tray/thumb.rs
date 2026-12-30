//! The dialog on a phone: what is chosen and the answers stand in a column at
//! the right thumb, and the list has the whole height.

use super::chosen::{spawn_gap, spawn_taken, takes_carried, tally};
use super::footer::spawn_answers;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::Interaction;

/// How wide the thumb's column is.
pub(super) const THUMB: f32 = crate::shellkit::phone::units(118.0);
/// An answer's height, and a chosen card's width.
const ANSWER: f32 = crate::shellkit::phone::units(40.0);
const CARD: f32 = crate::shellkit::phone::units(30.0);

pub(super) fn spawn_thumb_column(
    commands: &mut Commands,
    d: &Drawing<'_>,
    it: &Interaction,
    taken: &[BrowseRow],
    stores: &mut Stores<'_, '_, '_>,
) -> Entity {
    let column = commands
        .spawn((
            Node {
                width: px(THUMB),
                flex_direction: FlexDirection::Column,
                row_gap: px(crate::shellkit::phone::GAP),
                padding: UiRect::all(px(crate::shellkit::phone::PAD)),
                border: UiRect::left(px(1)),
                flex_shrink: 0.0,
                min_height: px(0),
                ..default()
            },
            takes_carried(palette::DIALOG_LIT, palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    let line = |words: String, ink: Color| {
        (
            Text::new(words),
            tf_bold(d.fonts, letters(11.0)),
            TextColor(ink),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    if !it.is_ordering() {
        let (said, missing) = tally(d, it);
        let said = commands.spawn(line(said, palette::DIALOG_INK)).id();
        commands.entity(column).add_child(said);
        if let Some(missing) = missing {
            let missing = commands.spawn(line(missing, palette::CANDLE)).id();
            commands.entity(column).add_child(missing);
        }
    }
    let cards = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::FlexStart,
                column_gap: px(6),
                row_gap: px(6),
                padding: UiRect::all(px(3)),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            crate::hud::scroll::Scrolls,
            ScrollPosition::default(),
        ))
        .id();
    for card in taken {
        let node = spawn_taken(commands, d, card, CARD, stores);
        commands.entity(cards).add_child(node);
    }
    let gap = spawn_gap(commands, CARD);
    commands.entity(cards).add_child(gap);
    commands.entity(column).add_child(cards);
    if d.keys.none_asked {
        let words = Phrase::GuardNoneSure.text(d.lang).to_owned();
        let asked = commands.spawn(line(words, palette::DIALOG_INK)).id();
        commands.entity(column).add_child(asked);
    }
    if let Some(refused) = &d.keys.refused {
        let refused = commands.spawn(line(refused.clone(), palette::DANGER)).id();
        commands.entity(column).add_child(refused);
    }
    let answers = spawn_answers(commands, d, it, ANSWER);
    commands.entity(column).add_children(&answers);
    column
}
