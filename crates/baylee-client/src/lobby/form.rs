//! A sheet's form: rows of a caption and what it sets, the captions in one
//! column down the sheet, and the small lines that say how a row stands.
//!
//! The Create-table sheet (`play::create`) and a chair's sheet
//! (`room::chair`) are both read this way, so one sheet looks like the
//! other. A row is as high as a control at least, and what stands under a
//! control keeps a line whether it has words or not: choosing in a form
//! never moves the rows under the choice.

use crate::shellkit::controls::{self, Kit};
use crate::shellkit::{Frame, px_fixed, tokens};
use bevy::prelude::*;

/// Width at factor 1. Long translations wrap within this column, leaving
/// the same space for inputs and presets in every language.
const CAPTION_W: f32 = 124.0;

/// Font Awesome's warning triangle.
const WARNING: char = '\u{f071}';

/// Table controls on the 720-high canvas of a tablet. Enlarging the controls
/// alone preserves the four columns and leaves portrait and card art
/// unscaled. A phone's own sizes are in points already and stay.
pub(crate) fn table_controls(mut kit: Kit) -> Kit {
    if kit.m.touch() && kit.m.frame != Frame::Phone {
        kit.m.hit = kit.m.hit.max(60.);
        kit.m.control = kit.m.control.max(60.);
        kit.m.small = kit.m.small.max(15.);
        kit.m.text = kit.m.text.max(17.);
    }
    kit
}

/// Keep the table's editable fields aligned with its buttons.
pub(super) fn table_targets(kit: Kit, mut fields: super::Metrics) -> (Kit, super::Metrics) {
    let kit = table_controls(kit);
    if kit.m.touch() {
        fields.tap = fields.tap.max(kit.m.hit);
        if !kit.m.on_a_phones_glass() {
            fields.field.0 = fields.field.0.max(kit.m.hit);
        }
        fields.text = fields.text.max(kit.m.text);
    }
    (kit, fields)
}

/// A separate corner target can use more room than a row of eight presets.
pub(crate) fn table_sheet(mut kit: Kit) -> Kit {
    if kit.m.touch() && kit.m.frame != Frame::Phone {
        kit.m.hit = kit.m.hit.max(72.);
    }
    kit
}

/// How a line under a control reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tone {
    /// It stands: a check, in the gain's green.
    Good,
    /// It will not play as it is: a triangle, in gold.
    Warn,
    /// It failed: in the danger's red.
    Bad,
    /// Plain words.
    Plain,
}

/// Whether a form at this size stands its captions over their controls: a
/// window too narrow for a column of captions beside them.
fn stacked(kit: Kit) -> bool {
    matches!(kit.m.frame, Frame::Phone | Frame::Compact)
}

/// A row's caption in words: the body's size, in muted ink.
pub(super) fn caption(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    let words = controls::label(commands, kit, text, kit.m.text, tokens::MUTED);
    fit_label(commands, words, Justify::Left);
    words
}

/// Bound the text, not the row height. Prefer whole words but allow a
/// long compound to break before it can cover a neighbouring control.
pub(super) fn fit_label(commands: &mut Commands, words: Entity, alignment: Justify) {
    commands.entity(words).insert((
        Node {
            min_width: px_fixed(0.0),
            width: percent(100),
            ..default()
        },
        TextLayout::new(alignment, bevy::text::LineBreak::WordOrCharacter),
        bevy::ui::LayoutConfig {
            use_rounding: false,
        },
    ));
}

/// One row of the form: `text` in the captions' column and `content`
/// stacked in the room beside it.
pub(super) fn row(commands: &mut Commands, kit: Kit, text: &str, content: &[Entity]) -> Entity {
    let words = caption(commands, kit, text);
    row_with(commands, kit, &[words], content)
}

/// [`row`] with a caption of the caller's own making: its words and what
/// follows them (the assistant's mark on a field it filled).
pub(super) fn row_with(
    commands: &mut Commands,
    kit: Kit,
    caption: &[Entity],
    content: &[Entity],
) -> Entity {
    let stacked = stacked(kit);
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: if stacked {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: if stacked {
                    AlignItems::Stretch
                } else {
                    AlignItems::FlexStart
                },
                column_gap: px_fixed(kit.m.gap),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // As high as a control, so the caption stands level with the first.
    let cell = commands
        .spawn((
            Node {
                width: if stacked {
                    percent(100)
                } else {
                    kit.m.px(CAPTION_W)
                },
                min_height: if stacked {
                    Val::Auto
                } else {
                    px_fixed(kit.m.hit)
                },
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cell).add_children(caption);
    let stack = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: if stacked { 0.0 } else { 1.0 },
                flex_basis: if stacked { Val::Auto } else { px(0) },
                min_width: px(0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(stack).add_children(content);
    commands.entity(row).add_children(&[cell, stack]);
    row
}

/// Controls side by side on one line of a row, `gap` apart; whichever of
/// them grows takes the room.
pub(super) fn beside(commands: &mut Commands, kit: Kit, items: &[Entity]) -> Entity {
    let line = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(line).add_children(items);
    line
}

/// A small line under a control, at least one line high so the rows under
/// it hold their place whatever it says.
pub(super) fn status(commands: &mut Commands, kit: Kit, tone: Tone, text: &str) -> Entity {
    let (glyph, ink) = match tone {
        Tone::Good => (Some(crate::hud::glyph::CHECK), tokens::GAIN),
        Tone::Warn => (Some(WARNING), tokens::GOLD),
        Tone::Bad => (Some(WARNING), tokens::DANGER),
        Tone::Plain => (None, tokens::MUTED),
    };
    let line = commands
        .spawn((
            Node {
                width: percent(100),
                min_height: px_fixed(kit.m.small * 1.35),
                align_items: AlignItems::FlexStart,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(glyph) = glyph {
        let mark = commands
            .spawn((
                Text::new(glyph.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.85),
                TextColor(ink),
                Node {
                    flex_shrink: 0.0,
                    margin: UiRect::top(kit.m.px(2.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(line).add_child(mark);
    }
    let words = commands
        .spawn((
            Text::new(text),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(if tone == Tone::Plain {
                tokens::MUTED
            } else {
                tokens::INK
            }),
            // A text node's own least width: one of nothing breaks the line
            // after every word (`parts::marked_line`).
            Node {
                flex_shrink: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(line).add_child(words);
    line
}

/// A line as high as a control, saying in words what a control would
/// otherwise set: the access of an adapter that needs no key, the rules a
/// template brings.
pub(super) fn said(commands: &mut Commands, kit: Kit, tone: Tone, text: &str) -> Entity {
    let line = status(commands, kit, tone, text);
    commands
        .entity(line)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.min_height = px_fixed(kit.m.hit);
            node.align_items = AlignItems::Center;
        });
    line
}
