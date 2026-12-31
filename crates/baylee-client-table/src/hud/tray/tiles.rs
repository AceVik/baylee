//! The tiles: every line as a picture, side by side, and a handful of cards
//! as large as all of them can stand.

use super::looks::{Stands, glow};
use super::notes::{often_words, secret_words};
use super::rows::{spawn_mark, spawn_picture, spawn_stepper, stands};
#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;
use baylee_client_core::browser::Line;
use baylee_client_core::browser::frame::Handful;

/// The lines of one run as tiles, laid across and wrapped.
///
/// The owner's *"einfach nur alle Karten in der Zone wie auf einer
/// Produktseite"*. A handful of them is drawn large enough to be read
/// ([`Handful`]); more share the width as small pictures.
pub(super) fn spawn_tiles(
    commands: &mut Commands,
    list: Entity,
    lines: &[Line],
    ctx: &GridCtx<'_>,
    stores: &mut Stores<'_, '_, '_>,
) {
    if lines.is_empty() {
        return;
    }
    let (art, air) = if let Some(laid) = ctx.large {
        (laid.card, HANDFUL_GAP)
    } else {
        let (_, tile, air) = tiles_across(ctx.measure);
        (tile - TRAY_TILE_CHROME, air)
    };
    let down = if ctx.large.is_some() {
        HANDFUL_GAP
    } else {
        super::air(super::TRAY_TILE_GAP)
    };
    let run = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(air),
                row_gap: px(down),
                // A handful stands in the middle of its room.
                justify_content: if ctx.large.is_some() {
                    JustifyContent::Center
                } else {
                    JustifyContent::FlexStart
                },
                padding: UiRect::axes(px(ctx.side), px(down / 2.0)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for line in lines {
        let tile = spawn_tile(commands, line, ctx, stores, art);
        commands.entity(run).add_child(tile);
    }
    commands.entity(list).add_child(run);
}

/// How many tiles stand in a line, how wide each is and the air between them.
/// Packed as whole tiles and drawn as pictures: what is shared out is the
/// node the wrap sees, and [`TRAY_TILE_CHROME`] is the difference.
pub(super) fn tiles_across(measure: f32) -> (usize, f32, f32) {
    grid_across(
        measure,
        TRAY_BIG_THUMB_W + TRAY_TILE_CHROME,
        TRAY_TILE_MAX + TRAY_TILE_CHROME,
        TRAY_TILE_GAP,
    )
}

/// One card, or several equal ones, as a picture.
///
/// Nothing is written under it: the picture has the name. It carries the two
/// things a picture cannot say for itself, whether it is chosen and where the
/// keyboard is, and both are the candle at two geometries: chosen is the
/// picture's **own** rim and a glow behind it, focus a rail outside. The
/// place in an order is a disc in the corner, how many there are a plate in
/// the other.
pub(super) fn spawn_tile(
    commands: &mut Commands,
    line: &Line,
    ctx: &GridCtx<'_>,
    stores: &mut Stores<'_, '_, '_>,
    width: f32,
) -> Entity {
    let row = &line.row;
    let stand = stands(ctx, line);
    // The focus rail is a border the tile always reserves and only the
    // focused one paints: a ring that appeared would move the tile.
    let tile = commands
        .spawn((
            TrayCard { object: row.id },
            UiButton,
            Node {
                width: px(width + TRAY_TILE_CHROME),
                padding: UiRect::all(px(2.0)),
                border: UiRect::all(px(TRAY_FOCUS)),
                // The card's own corner plus what stands outside it, so the
                // focus ring is concentric with the picture.
                border_radius: BorderRadius::all(px(width * 0.0476 + TRAY_TILE_CHROME / 2.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(if row.standing.focused {
                palette::CANDLE_EDGE
            } else {
                Color::NONE
            }),
            // Both ends stated, because `Feel::new` shades towards white and
            // keeps the alpha. Lifted, where a row is not: a picture answers
            // the pointer by being picked up a little.
            Feel::rising_to(Color::NONE, palette::DIALOG_LIT),
        ))
        .id();
    super::rows::grabbable(commands, tile, row);
    let art = spawn_picture(commands, ctx, row, width, stand, stores);
    if stand == Stands::Chosen {
        let large = ctx.large.is_some();
        commands.entity(art).insert((
            Outline::new(px(if large { 3.0 } else { 2.0 }), px(0), palette::CANDLE),
            glow(if large { 18.0 } else { 10.0 }),
        ));
    } else {
        light_thumb(commands, art, reach_in(ctx.lit, row.id));
    }
    commands.entity(tile).add_child(art);
    spawn_corners(commands, tile, line, ctx, width);
    tile
}

/// What stands in the corners of a tile: its place in an order, how many of
/// it there are, and a quiet word.
fn spawn_corners(
    commands: &mut Commands,
    tile: Entity,
    line: &Line,
    ctx: &GridCtx<'_>,
    width: f32,
) {
    let row = &line.row;
    let large = ctx.large.is_some();
    if row.place.is_some() || (large && line.taken > 0) {
        let side = if large {
            (width * 0.17).clamp(24.0, 36.0)
        } else {
            20.0
        };
        let disc = spawn_mark(commands, ctx.fonts, row, side);
        commands
            .entity(disc)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.position_type = PositionType::Absolute;
                node.left = px(if large { -2.0 } else { 4.0 });
                node.top = px(if large { -2.0 } else { 4.0 });
                node.border_radius = BorderRadius::MAX;
            });
        if large {
            commands.entity(disc).insert(palette::elevation_plate());
        }
        commands.entity(tile).add_child(disc);
    }
    if let Some(mark) = helper::mark_of(commands, ctx, row.id) {
        commands
            .entity(mark)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.position_type = PositionType::Absolute;
                node.right = px(4);
                node.top = px(4);
            });
        commands.entity(tile).add_child(mark);
    }
    if line.copies.len() > 1 {
        let many = if ctx.asked && ctx.several && row.standing.selectable && width >= 90.0 {
            spawn_stepper(commands, ctx.fonts, ctx.lang, line)
        } else {
            let says = format!("\u{d7}{}", line.copies.len());
            dialog_label(commands, ctx.fonts, &says, 12.0, palette::DIALOG_INK)
        };
        let plate = spawn_plate(commands, many);
        commands.entity(tile).add_child(plate);
        return;
    }
    // How often it was found before, or an administrator's word on it: a tile
    // has no note to say it in.
    let tag = row
        .often
        .map(often_words)
        .or_else(|| secret_words(ctx.lang, row));
    if let Some(words) = tag {
        let says = dialog_text(
            commands,
            ctx.fonts,
            &words,
            super::letters(TRAY_BADGE_SIZE),
            palette::LEDGE_SOFT,
        );
        let plate = spawn_plate(commands, says);
        commands.entity(tile).add_child(plate);
    }
}

/// A dark plate in the lower corner of a tile.
fn spawn_plate(commands: &mut Commands, holds: Entity) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(5),
                bottom: px(5),
                padding: UiRect::axes(px(6), px(2)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .add_child(holds)
        .id()
}

/// The air round a large card.
pub(super) const HANDFUL_GAP: f32 = 14.0;

/// How a handful is laid out in the list: `blocks` of them, each under a
/// heading where `headed`.
pub(super) fn handful(blocks: &[usize], headed: bool, measure: f32, high: f32) -> Handful {
    Handful::of(
        blocks,
        baylee_client_core::browser::frame::Room {
            wide: measure,
            high,
            gap: HANDFUL_GAP,
            chrome: TRAY_TILE_CHROME,
            heading: if headed {
                super::groups::head_high()
            } else {
                0.0
            },
        },
    )
}
