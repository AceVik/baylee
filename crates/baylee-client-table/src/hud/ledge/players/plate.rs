//! A seat on a phone: one short plate that lies over the table's corner, with
//! the name, the cards in hand and the life. Whose turn it is stands on its
//! edge as on every chip, and all the rest is on the board a tap opens.

use super::{Detail, GROUP_GAP, ICON_GAP, SeatFacts, Tier, Writing, icon, life, table_icon, text};
use crate::hud::{UiFonts, glyph, palette};
use crate::shellkit::phone;
use bevy::prelude::*;

/// How far a plate grows with the size its reader wants the words in.
pub(super) const STEP_MOST: f32 = 1.15;

/// The life is what one looks for on it.
const LIFE_PT: f32 = 13.0;
/// The name and the hand, as small as a phone still shows letters well.
const WORDS_PT: f32 = 10.5;
const PAD: f32 = 6.0;
const ROUND: f32 = 8.0;

/// How many plates stand with the usual gap; more of them stand closer.
const LOOSE: usize = 3;

/// The column down the window's left edge: no box round it, and no taller
/// than `most`, past which it scrolls.
pub(super) fn column(most: f32, seats: usize, step: f32) -> Node {
    let gap = if seats > LOOSE { 2.0 } else { phone::GAP };
    #[allow(clippy::cast_precision_loss)] // a handful of seats
    let tall = seats as f32 * (phone::PLATE_H * step + gap);
    Node {
        position_type: PositionType::Absolute,
        top: px(phone::TOP),
        left: px(phone::EDGE),
        max_height: px(most),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        row_gap: px(gap),
        overflow: if tall > most + gap {
            Overflow::scroll_y()
        } else {
            Overflow::visible()
        },
        ..default()
    }
}

/// The strip's own ground, which a phone's plates stand without.
pub(super) fn ground(commands: &mut Commands, strip: Entity, phone: bool) {
    commands.entity(strip).insert(if phone {
        (
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            BoxShadow::default(),
        )
    } else {
        (
            BackgroundColor(palette::DIALOG_LIT),
            BorderColor::all(palette::DIALOG_LINE),
            palette::elevation_upward(),
        )
    });
}

/// Gives a chip a plate's box, and stands its `badge` beside it, where it
/// covers no other plate.
pub(super) fn shape(commands: &mut Commands, chip: Entity, badge: Entity, step: f32) {
    commands
        .entity(chip)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.width = px(phone::PLATE_W * step);
            node.height = px(phone::PLATE_H * step);
            node.border_radius = BorderRadius::all(px(ROUND));
            node.overflow = Overflow::visible();
        });
    commands
        .entity(badge)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.left = percent(100);
            node.margin.left = px(phone::GAP);
            node.bottom = px(phone::PLATE_H * step * 0.25);
        });
}

/// Its one line.
pub(super) fn write(
    commands: &mut Commands,
    fonts: &UiFonts,
    facts: &SeatFacts,
    step: f32,
    (name_ink, soft, ink): (Color, Color, Color),
    flash: Option<bool>,
) -> Entity {
    let line = commands
        .spawn((
            Writing,
            Node {
                width: percent(100),
                height: percent(100),
                min_width: px(0),
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(px(PAD)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let short = facts.short_name(Tier::Plate);
    let size = WORDS_PT * step;
    let name = text(commands, &fonts.bold, fonts, &short, size, name_ink, 0.0);
    commands
        .entity(name)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_shrink = 1.0;
            node.flex_basis = px(0);
            node.min_width = px(0);
            node.overflow = Overflow::clip_x();
        });
    let mut parts = vec![name];
    if facts.attackable {
        parts.insert(
            0,
            icon(
                commands,
                fonts,
                glyph::BULLSEYE,
                palette::CANDLE,
                ICON_GAP,
                step,
            ),
        );
    }
    if facts.lost() {
        parts.push(icon(commands, fonts, glyph::SKULL, soft, 0.0, step));
        commands.entity(line).add_children(&parts);
        return line;
    }
    // What can lose the game soon is said here; how much it is, by the board.
    if facts.plate.details.iter().any(|d| d.dangerous()) {
        let mark = glyph::SKULL;
        parts.push(icon(
            commands,
            fonts,
            mark,
            palette::DANGER,
            GROUP_GAP,
            step,
        ));
    }
    for detail in &facts.plate.details {
        let Detail::Hand { unlimited, .. } = *detail else {
            continue;
        };
        if let Some(mark) = crate::hud::seatbar::attached::detail_glyph(*detail) {
            parts.push(table_icon(commands, fonts, mark, soft, ICON_GAP, step));
        }
        let ink = if unlimited { palette::CANDLE } else { ink };
        let size = WORDS_PT * step;
        let number = detail.number();
        parts.push(text(
            commands,
            &fonts.text,
            fonts,
            &number,
            size,
            ink,
            GROUP_GAP,
        ));
    }
    parts.push(life(commands, fonts, facts, LIFE_PT * step, ink, flash));
    commands.entity(line).add_children(&parts);
    line
}
