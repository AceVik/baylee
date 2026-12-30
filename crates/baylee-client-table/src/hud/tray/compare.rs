//! A comparison lives in the list's place. The tiles remain ordinary cards,
//! with the same press, preview and keyboard focus as in the list.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::browser::{Line, frame::Handful};
use baylee_client_core::card_face::TextBlock;

pub(super) fn strip_height() -> f32 {
    tall(30.0)
}

pub(super) fn strip(commands: &mut Commands, d: &Drawing<'_>, compared: &[BrowseRow]) -> Entity {
    let words = match compared {
        [] if FINGER.get().phone => Phrase::BrowseGatherTwo.text(d.lang).to_owned(),
        [] => Phrase::BrowseGather.text(d.lang).to_owned(),
        [one] => Phrase::BrowseCompareWith.fill(d.lang, &[&one.name]),
        _ => Phrase::BrowseCompareMore.text(d.lang).to_owned(),
    };
    let label = elided(
        commands,
        tf_bold(d.fonts, letters(TRAY_TYPE_SIZE)),
        &words,
        palette::CANDLE,
    );
    let close = round_button(commands, d.fonts, glyph::CLOSE, tall(HEAD_BTN), false);
    commands.entity(close).insert((
        TrayAct::Compare,
        Hint(Phrase::BrowseEndCompare.text(d.lang).to_owned()),
    ));
    commands
        .spawn((
            Node {
                height: px(strip_height()),
                flex_shrink: 0.0,
                padding: UiRect::horizontal(px(air(TRAY_SIDE))),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(air(TRAY_GAP)),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LIT),
            Pickable::IGNORE,
        ))
        .add_children(&[label, close])
        .id()
}

pub(super) fn draw(
    commands: &mut Commands,
    list: Entity,
    rows: Vec<BrowseRow>,
    ctx: &GridCtx<'_>,
    stores: &mut Stores<'_, '_, '_>,
) {
    let phone = FINGER.get().phone;
    let more = rows.len() < ctx.browser.compare_limit();
    let gap = air(if phone { TRAY_GAP } else { TRAY_SIDE });
    let plus = tall(TRAY_FOOT_H);
    let room = ctx.measure - if more { plus + gap } else { 0.0 };
    let count = f32::from(u16::try_from(rows.len()).unwrap_or_default().max(1));
    let share = ((room + gap) / count - gap).floor();
    let width = if phone {
        (share / 2.0).min(150.0)
    } else {
        (share - TRAY_TILE_CHROME).min(Handful::WIDEST)
    }
    .max(1.0);
    let run = commands
        .spawn((
            Node {
                column_gap: px(gap),
                padding: UiRect::axes(px(ctx.side), px(air(TRAY_ROW_PAD))),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Start,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).add_child(run);
    for row in rows {
        let line = Line::of(row);
        let tile = tiles::spawn_tile(commands, &line, ctx, stores, width);
        let column = commands
            .spawn((
                Node {
                    width: px(if phone {
                        share
                    } else {
                        width + TRAY_TILE_CHROME
                    }),
                    flex_direction: if phone {
                        FlexDirection::Row
                    } else {
                        FlexDirection::Column
                    },
                    align_items: AlignItems::Start,
                    column_gap: px(gap),
                    row_gap: px(gap),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(tile)
            .id();
        let body = words(commands, ctx, &line.row);
        commands.entity(column).add_child(body);
        commands.entity(run).add_child(column);
    }
    if more {
        let add = round_button(commands, ctx.fonts, glyph::PLUS, plus, true);
        commands
            .entity(add)
            .insert((
                TrayAct::MoreCards,
                Hint(Phrase::BrowseCompareMore.text(ctx.lang).to_owned()),
            ))
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.height = px(width * TRAY_THUMB_H / TRAY_THUMB_W + TRAY_TILE_CHROME);
                node.border_radius = btn_radius();
            });
        commands.entity(run).add_child(add);
    }
}

/// Keep every line, including reminders and mana symbols. The entire run
/// scrolls together so cards at the same height stay beside one another.
fn words(commands: &mut Commands, ctx: &GridCtx<'_>, row: &BrowseRow) -> Entity {
    let body = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                width: if FINGER.get().phone {
                    auto()
                } else {
                    percent(100)
                },
                flex_grow: 1.0,
                min_width: px(0),
                padding: UiRect::horizontal(px(if FINGER.get().phone {
                    0.0
                } else {
                    TRAY_TILE_CHROME / 2.0
                })),
                row_gap: px(air(TRAY_ROW_PAD)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = title(commands, ctx, row);
    commands.entity(body).add_child(title);
    if let Some(face) = rows::facts_of(row, ctx.view, ctx.faces) {
        details(commands, ctx, body, &face);
    }
    body
}

/// Keep the corner of the print free for the price and the chosen mark.
fn title(commands: &mut Commands, ctx: &GridCtx<'_>, row: &BrowseRow) -> Entity {
    let name = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: px(0),
                ..default()
            },
            Text::new(row.name.clone()),
            tf_bold(ctx.fonts, letters(TRAY_NAME_SIZE)),
            TextColor(palette::DIALOG_INK),
            Pickable::IGNORE,
        ))
        .id();
    let remove = round_button(commands, ctx.fonts, glyph::CLOSE, tall(HEAD_BTN), false);
    commands.entity(remove).insert((
        TrayAct::Remove(row.id),
        Hint(Phrase::BrowseCompareRemove.text(ctx.lang).to_owned()),
    ));
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(air(TRAY_ROW_PAD)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[name, remove])
        .id()
}

fn details(commands: &mut Commands, ctx: &GridCtx<'_>, body: Entity, face: &CardFace) {
    // Keep types and rules level across the desk even beside a land.
    if !FINGER.get().phone || !face.cost.is_empty() {
        let pip = letters(TRAY_NAME_SIZE);
        let cost = rows::spawn_cost(commands, ctx.fonts, face, pip);
        commands
            .entity(cost)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.min_height = px(pip);
                node.flex_wrap = FlexWrap::Wrap;
            });
        commands.entity(body).add_child(cost);
    }
    let kind = commands
        .spawn((
            Text::new(face.type_line.clone()),
            tf(ctx.fonts, letters(TRAY_TYPE_SIZE)),
            TextColor(palette::CANDLE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(body).add_child(kind);
    for block in &face.body {
        let ink = if matches!(block, TextBlock::Rules(_)) {
            palette::DIALOG_INK
        } else {
            palette::DIALOG_SOFT
        };
        let line = crate::manaui::spawn_rich(
            commands,
            ctx.fonts,
            block.text(),
            letters(TRAY_SAYS_SIZE),
            ink,
        );
        commands.entity(body).add_child(line);
    }
    if let Some(stats) = rows::stats_of(face) {
        let stats = dialog_label(
            commands,
            ctx.fonts,
            &stats,
            letters(TRAY_TYPE_SIZE),
            palette::DIALOG_INK,
        );
        commands.entity(body).add_child(stats);
    }
}
