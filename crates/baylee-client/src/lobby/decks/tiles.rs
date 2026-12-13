//! The three shelf views share the same actions, ranks and deck identity.
#[allow(clippy::wildcard_imports)] // the shelf's own vocabulary
use super::*;

/// A deck tile (§2.4 Tile), rendered in the active `DecksView` (`Gallery`,
/// `List`, or `Compact`).
#[allow(clippy::too_many_arguments)]
pub(in crate::lobby) fn tile(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    view: DecksView,
    look: &TileLook,
    actions: &[Entity],
    more: Entity,
    open: Option<Press>,
) -> Entity {
    match view {
        DecksView::Gallery => tile_gallery(commands, kit, lang, look, actions, more, open),
        DecksView::List => tile_list(commands, kit, lang, look, actions, more, open),
        DecksView::Compact => tile_compact(commands, kit, lang, look, actions, more, open),
    }
}

/// Gallery view tile: balanced header band with artwork + artist credit, title + star,
/// commander/signature subtitle, mana identity discs, stats & meta row, achievement
/// rank badge, format badges, and footer actions.
#[allow(clippy::too_many_lines)]
fn tile_gallery(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    look: &TileLook,
    actions: &[Entity],
    more: Entity,
    open: Option<Press>,
) -> Entity {
    let phone = kit.m.frame == ShellFrame::Phone;
    let border_px = if look.star || look.rank_tier >= 4 {
        1.5
    } else {
        1.0
    };
    let card = commands
        .spawn((
            Role::Tile,
            Node {
                flex_direction: FlexDirection::Column,
                min_height: px_fixed(kit.m.tile),
                min_width: px(0),
                border: UiRect::all(px_fixed(border_px)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
        ))
        .id();
    let pad = kit.m.scaled(if phone { 8.0 } else { 12.0 });
    decorate_tile_card(commands, card, look, open, pad - 3.0);

    // The band: the picture beside the words, and the picture's credit as a
    // line under both, so every tile's words start at the same place and no
    // artist's name decides how tall the band is.
    let band = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(5.0),
                padding: UiRect::all(px_fixed(pad)),
                border: UiRect::bottom(px_fixed(1.0)),
                border_radius: BorderRadius::top(px_fixed(tokens::RADIUS_PANEL - 1.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.55)),
            parts::identity_gradient(look.identity),
            Pickable::IGNORE,
        ))
        .id();
    let lead = commands
        .spawn((
            Node {
                column_gap: kit.m.px(12.0),
                align_items: AlignItems::FlexStart,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(band).add_child(lead);
    if let Some((picture, credit)) = tile_art(commands, kit, lang, look, 90.0) {
        commands.entity(lead).add_child(picture);
        commands.entity(band).add_child(credit);
    }
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                row_gap: kit.m.px(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title_row = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexStart,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = commands
        .spawn((
            Text::new(look.name),
            crate::hud::tf_bold(kit.fonts, kit.m.text * 1.12),
            TextColor(tokens::INK),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(title_row).add_child(name);
    let tools = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(2.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(star) = spawn_star(commands, kit, lang, look) {
        commands.entity(tools).add_child(star);
    }
    commands.entity(tools).add_child(more);
    commands.entity(title_row).add_child(tools);
    commands.entity(words).add_child(title_row);

    if let Some(sub) = subtitle_line(commands, kit, look, 44, kit.m.small * 0.96) {
        commands.entity(words).add_child(sub);
    }
    if !phone && !look.identity.is_empty() {
        let discs = parts::identity_discs(commands, kit, look.identity);
        commands.entity(words).add_child(discs);
    }
    commands.entity(lead).add_child(words);

    let inside = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: kit.m.px(if phone { 5.0 } else { 8.0 }),
                padding: UiRect::all(px_fixed(pad)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(blurb) = look.blurb {
        let said = commands
            .spawn((
                Text::new(shortened(blurb, 84)),
                crate::hud::tf(kit.fonts, kit.m.small),
                TextColor(tokens::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(inside).add_child(said);
    }

    // Meta + Central Statistics line
    let meta_row = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(3.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let meta = parts::line(commands, kit, &look.meta, kit.m.small, tokens::MUTED);
    commands.entity(meta_row).add_child(meta);
    if let Some(stat_lbl) = stats_label(commands, kit, look, 64, kit.m.small * 0.94) {
        commands.entity(meta_row).add_child(stat_lbl);
    }
    commands.entity(inside).add_child(meta_row);

    let badges = parts::row(commands, kit, true);
    if phone && !look.identity.is_empty() {
        let letters = parts::badge(commands, kit, look.identity, tokens::INK);
        commands.entity(badges).add_child(letters);
    }
    for (said, ink) in &look.badges {
        let b = parts::badge(commands, kit, said, *ink);
        commands.entity(badges).add_child(b);
    }
    if let Some(rank_pill) = spawn_rank_badge(commands, kit, look) {
        commands.entity(badges).add_child(rank_pill);
    }
    commands.entity(inside).add_child(badges);

    if !actions.is_empty() {
        let row = commands
            .spawn((
                Node {
                    margin: UiRect::top(Val::Auto),
                    padding: UiRect::top(kit.m.px(4.0)),
                    column_gap: kit.m.px(6.0),
                    row_gap: kit.m.px(6.0),
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::NoWrap,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_children(actions);
        commands.entity(inside).add_child(row);
    }
    commands.entity(card).add_children(&[band, inside]);
    card
}

/// List view tile: sleek horizontal row with artwork thumbnail on the left,
/// deck name + commander/blurb + identity discs in the middle, badges & stats,
/// and action buttons on the right.
#[allow(clippy::too_many_lines)]
fn tile_list(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    look: &TileLook,
    actions: &[Entity],
    more: Entity,
    open: Option<Press>,
) -> Entity {
    let phone = kit.m.frame == ShellFrame::Phone;
    let border_px = if look.star || look.rank_tier >= 4 {
        1.5
    } else {
        1.0
    };
    let card = commands
        .spawn((
            Role::Tile,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(14.0),
                row_gap: kit.m.px(8.0),
                flex_wrap: if phone {
                    FlexWrap::Wrap
                } else {
                    FlexWrap::NoWrap
                },
                padding: UiRect::axes(kit.m.px(14.0), kit.m.px(10.0)),
                border: UiRect::all(px_fixed(border_px)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
            parts::identity_gradient(look.identity),
        ))
        .id();
    decorate_tile_card(commands, card, look, open, kit.m.scaled(8.0));

    let lead = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.0),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: kit.m.px(200.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // The row is as tall as its picture: the credit is the last of the three
    // lines beside it, not a box under a 74-px thumbnail.
    let art = tile_art(commands, kit, lang, look, 84.0);
    if let Some((picture, _)) = art {
        commands.entity(lead).add_child(picture);
    }
    let info = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title_row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = commands
        .spawn((
            Text::new(look.name),
            crate::hud::tf_bold(kit.fonts, kit.m.text * 1.08),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(title_row).add_child(name);
    if !look.identity.is_empty() {
        let discs = parts::identity_discs(commands, kit, look.identity);
        commands.entity(title_row).add_child(discs);
    }
    for (said, ink) in &look.badges {
        let b = parts::badge(commands, kit, said, *ink);
        commands.entity(title_row).add_child(b);
    }
    if let Some(rank_pill) = spawn_rank_badge(commands, kit, look) {
        commands.entity(title_row).add_child(rank_pill);
    }
    commands.entity(info).add_child(title_row);

    let mut sub_parts = Vec::new();
    if let Some(sub) = &look.subtitle {
        sub_parts.push(shortened(sub, 48));
    }
    sub_parts.push(look.meta.clone());
    if let Some((_, stats_text, _)) = &look.stats_line {
        sub_parts.push(stats_text.clone());
    }
    if let Some(blurb) = look.blurb {
        sub_parts.push(shortened(blurb, 64));
    }
    let meta = parts::line(
        commands,
        kit,
        &sub_parts.join("  ·  "),
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(info).add_child(meta);
    if let Some((_, credit)) = art {
        commands.entity(info).add_child(credit);
    }
    commands.entity(lead).add_child(info);
    commands.entity(card).add_child(lead);

    let row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(actions);
    if let Some(star) = spawn_star(commands, kit, lang, look) {
        commands.entity(row).add_child(star);
    }
    commands.entity(row).add_child(more);
    commands.entity(card).add_child(row);
    card
}

/// Compact view tile: dense mini-card for large deck collections, showing
/// identity gradient, artwork thumbnail, deck name, badges, stats, and actions
/// in a tight footprint.
#[allow(clippy::too_many_lines)]
fn tile_compact(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    look: &TileLook,
    actions: &[Entity],
    more: Entity,
    open: Option<Press>,
) -> Entity {
    let border_px = if look.star || look.rank_tier >= 4 {
        1.5
    } else {
        1.0
    };
    let card = commands
        .spawn((
            Role::Tile,
            Node {
                flex_direction: FlexDirection::Column,
                min_width: px(0),
                row_gap: kit.m.px(6.0),
                padding: UiRect::all(kit.m.px(10.0)),
                border: UiRect::all(px_fixed(border_px)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
            parts::identity_gradient(look.identity),
        ))
        .id();
    decorate_tile_card(commands, card, look, open, kit.m.scaled(8.0));

    let head = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Start,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let art = tile_art(commands, kit, lang, look, 50.0);
    if let Some((picture, _)) = art {
        commands.entity(head).add_child(picture);
    }
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                row_gap: kit.m.px(3.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = commands
        .spawn((
            Text::new(shortened(look.name, 28)),
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(words).add_child(name);
    if !look.identity.is_empty() {
        let discs = parts::identity_discs(commands, kit, look.identity);
        commands.entity(words).add_child(discs);
    }
    commands.entity(head).add_child(words);
    let tools = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(2.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(star) = spawn_star(commands, kit, lang, look) {
        commands.entity(tools).add_child(star);
    }
    commands.entity(tools).add_child(more);
    commands.entity(head).add_child(tools);
    commands.entity(card).add_child(head);
    // Keep metadata and art credit full-width below the header so narrow
    // columns beside the thumbnail never wrap them into tall multi-line slits.
    let meta = parts::line(
        commands,
        kit,
        &shortened(&look.meta, 40),
        kit.m.small * 0.92,
        tokens::MUTED,
    );
    commands.entity(card).add_child(meta);
    if let Some(stat_lbl) = stats_label(commands, kit, look, 36, kit.m.small * 0.88) {
        commands.entity(card).add_child(stat_lbl);
    }
    if let Some((_, credit)) = art {
        commands.entity(card).add_child(credit);
    }

    let badges = parts::row(commands, kit, true);
    for (said, ink) in &look.badges {
        let b = parts::badge(commands, kit, said, *ink);
        commands.entity(badges).add_child(b);
    }
    if let Some(rank_pill) = spawn_rank_badge(commands, kit, look) {
        commands.entity(badges).add_child(rank_pill);
    }
    commands.entity(card).add_child(badges);

    if !actions.is_empty() {
        let row = commands
            .spawn((
                Node {
                    margin: UiRect::top(Val::Auto),
                    column_gap: kit.m.px(6.0),
                    row_gap: kit.m.px(6.0),
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_children(actions);
        commands.entity(card).add_child(row);
    }
    card
}
