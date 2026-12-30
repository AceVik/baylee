//! The tiles: every card in the ticked zones as a picture, side by side.

use super::notes::{often_words, secret_words};
use super::rows::{run_of, spawn_mark, spawn_run_head, spawn_thumb};
#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;

/// Every card in the ticked zones, as tiles.
///
/// The owner's *"einfach nur alle Karten in der Zone wie auf einer
/// Produktseite"*. The rows are the same rows the lists draw — same filter,
/// same sort, same order — and the only thing that changes is that they are
/// laid across and wrapped instead of down.
///
/// The runs keep the sort's order rather than being regrouped by zone, which
/// is not a choice: [`BrowseZone`]'s `Ord` **is** the tab order and
/// `Browser::rows` already emits zone by zone in it, so walking the rows in
/// order and starting a new run whenever the zone changes gives exactly the
/// grouping the tabs promise. A grid that sorted itself again would be a
/// second opinion about an order that already has one.
#[allow(clippy::too_many_arguments)] // the rows, the measure, and the stores
pub(super) fn spawn_grid(
    commands: &mut Commands,
    list: Entity,
    lang: Lang,
    rows: &[BrowseRow],
    ctx: GridCtx<'_>,
    textures: &mut CardTextures,
    assets: &AssetServer,
    cards: &mut Option<&mut UiCards<'_>>,
) {
    let (_, tile, air) = tiles_across(ctx.measure);
    let art = tile - TRAY_TILE_CHROME;
    let mut run: Option<((bool, BrowseZone), Entity)> = None;
    for row in rows {
        let open = match run {
            Some((of, node)) if of == run_of(row) => node,
            _ => {
                if let Some(head) = spawn_run_head(commands, lang, row, &ctx) {
                    commands.entity(list).add_child(head);
                }
                let node = commands
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: px(air),
                            row_gap: px(super::air(super::TRAY_TILE_GAP)),
                            padding: UiRect::axes(
                                px(super::air(super::TRAY_SIDE)),
                                px(super::air(super::TRAY_TILE_GAP)),
                            ),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(list).add_child(node);
                run = Some((run_of(row), node));
                node
            }
        };
        let node = spawn_tile(commands, lang, row, &ctx, textures, assets, cards, art);
        commands.entity(open).add_child(node);
    }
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

/// One card in the grid.
///
/// Nothing is written on it and nothing under it. A name under a 73-pixel
/// column clips on most of the pool, and a clipped name is worse than no name
/// — the hover preview already says which card this is, in full, with its
/// text. What the tile has to carry instead is the two things a picture
/// cannot say for itself: whether it is chosen, and where the keyboard is.
///
/// Those two are the same colour at two geometries, which is deliberate.
/// Chosen is the tile's **own** border going candle, tight against the art;
/// focus is a rail standing outside it. So a tile that is both reads as two
/// concentric rings and neither can be mistaken for the other — where a wash
/// over the art, which is what the list uses, would dim the one thing the
/// tile is *for*.
///
/// The ordering number is the list's own candle disc, moved into the tile's
/// top-left corner over the art. Carrying the same mark between the views is
/// what lets a player change view in the middle of an ordering without having
/// to learn it again.
#[allow(clippy::too_many_arguments)] // the row, the context, and the stores
fn spawn_tile(
    commands: &mut Commands,
    lang: Lang,
    row: &BrowseRow,
    ctx: &GridCtx<'_>,
    textures: &mut CardTextures,
    assets: &AssetServer,
    cards: &mut Option<&mut UiCards<'_>>,
    width: f32,
) -> Entity {
    // The focus rail is a border the tile always reserves and only the
    // focused one paints, for the reason a row reserves its own: a ring that
    // appeared would move the tile, and a grid that stepped about as the
    // focus crossed it is worse to read than a grid with no focus at all.
    let tile = commands
        .spawn((
            TrayCard { object: row.id },
            UiButton,
            Node {
                width: px(width + TRAY_TILE_CHROME),
                padding: UiRect::all(px(2.0)),
                border: UiRect::all(px(TRAY_FOCUS)),
                // The card's own corner plus what stands outside it, so the
                // focus ring is concentric with the picture rather than
                // squarer than it — the same arithmetic the panel's head
                // does against the sheet.
                border_radius: BorderRadius::all(px(width * 0.0476 + TRAY_TILE_CHROME / 2.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            // Nothing, chosen or not — and that is the one place this tile
            // parts company with a row. A row says chosen with a wash across
            // its whole line; a tile's whole line *is* the picture, so the
            // wash would dim the one thing it is for. The candle edge below
            // carries the claim instead. Written as the plain rest colour
            // because `Feel` owns this field from its first tick: a wash set
            // here and not named in the `Feel` is a wash nobody ever sees.
            BackgroundColor(Color::NONE),
            BorderColor::all(if row.standing.focused {
                palette::CANDLE_EDGE
            } else {
                Color::NONE
            }),
            // Both ends stated, because `Feel::new` shades towards white and
            // keeps the alpha: a tile resting at nothing would be lifted to a
            // brighter nothing and never answer the pointer.
            //
            // Lifted, where a row is not. A row is a line of writing and
            // growing it grows the sentence; a tile is a picture, and the
            // pointer picking it up a little is what a picture answers with.
            // The gap is what it grows into — a `UiTransform` scale moves
            // nothing else on the row it is in.
            Feel::rising_to(Color::NONE, palette::DIALOG_LIT),
        ))
        .id();

    let art = spawn_thumb(
        commands,
        lang,
        row,
        ctx.statics,
        textures,
        assets,
        ctx.fonts,
        cards,
        width,
    );
    light_thumb(commands, art, reach_in(ctx.lit, row.id));
    // Chosen is the art's own edge, which is why it is inserted here rather
    // than being a property of the tile: a second frame around the picture
    // would read as a card in a holder.
    if row.standing.selected {
        commands
            .entity(art)
            .insert(Outline::new(px(2), px(0), palette::CANDLE));
    }
    commands.entity(tile).add_child(art);

    // The ordering number, over the art's top-left corner. Nothing is drawn
    // for a plain tick: the candle edge above has already said it, and a box
    // in the corner of a picture is a box over a picture.
    if row.place.is_some() {
        let disc = spawn_mark(commands, ctx.fonts, row, 20.0);
        commands.entity(disc).insert(Node {
            position_type: PositionType::Absolute,
            left: px(4),
            top: px(4),
            width: px(20),
            height: px(20),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        });
        commands.entity(tile).add_child(disc);
    }
    // How often it was found before, or an administrator's word on it, quiet
    // in the lower corner: a tile has no badge to say it in.
    let tag = row
        .often
        .map(often_words)
        .or_else(|| secret_words(lang, row));
    if let Some(words) = tag {
        let says = dialog_text(
            commands,
            ctx.fonts,
            &words,
            super::letters(TRAY_BADGE_SIZE),
            palette::DIALOG_SOFT,
        );
        let tag = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: px(4),
                    bottom: px(4),
                    padding: UiRect::axes(px(5), px(2)),
                    border_radius: btn_radius(),
                    ..default()
                },
                BackgroundColor(palette::DIALOG),
                Pickable::IGNORE,
            ))
            .add_child(says)
            .id();
        commands.entity(tile).add_child(tag);
    }
    tile
}
