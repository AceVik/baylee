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

/// One line even when a long title or signature arrives from Central later.
fn clipped_line(commands: &mut Commands, text: &str, font: TextFont, ink: Color) -> Entity {
    let clip = commands
        .spawn((
            Node {
                min_width: px_fixed(0.0),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(text),
            crate::buildui::ElideText::new(text),
            TextLayout::no_wrap(),
            font,
            TextColor(ink),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(clip).add_child(label);
    clip
}

fn horizontal(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

fn gallery_title(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    look: &TileLook,
    more: Entity,
) -> Entity {
    let row = horizontal(commands, kit);
    let name = clipped_line(
        commands,
        look.name,
        crate::hud::tf_bold(kit.fonts, kit.m.text * 1.14),
        tokens::INK,
    );
    commands.entity(row).add_child(name);
    if let Some(star) = spawn_star(commands, kit, lang, look) {
        commands.entity(row).add_child(star);
    }
    commands.entity(row).add_child(more);
    row
}

fn details(commands: &mut Commands, kit: Kit, lang: Lang, look: &TileLook) -> Entity {
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                justify_content: JustifyContent::Center,
                row_gap: kit.m.px(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(name) = &look.subtitle {
        let row = horizontal(commands, kit);
        if look.crowned {
            let crown = commands
                .spawn((
                    Text::new(CROWN.to_string()),
                    crate::hud::icon_tf(kit.fonts, kit.m.small * 0.88),
                    TextColor(tokens::GOLD),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(row).add_child(crown);
        }
        let sub = clipped_line(
            commands,
            name,
            crate::hud::tf_bold(kit.fonts, kit.m.text * 0.94),
            tokens::INK,
        );
        commands.entity(row).add_child(sub);
        commands.entity(words).add_child(row);
    }
    let identity = horizontal(commands, kit);
    if !look.identity.is_empty() {
        let mana = parts::identity_discs(commands, kit, look.identity);
        commands.entity(identity).add_child(mana);
    }
    if let Some(style) = look.style {
        let name = clipped_line(
            commands,
            style.text(lang),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            tokens::ACCENT,
        );
        commands.entity(identity).add_child(name);
    }
    let row = horizontal(commands, kit);
    let meta = clipped_line(
        commands,
        &look.meta,
        crate::hud::tf(kit.fonts, kit.m.small),
        tokens::MUTED,
    );
    commands.entity(row).add_child(meta);
    commands.entity(words).add_children(&[identity, row]);
    words
}

/// The title has a full line. A second band keeps a constant footprint
/// while the signature, artist and image resolve independently.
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
    let pad = kit.m.scaled(if phone { 8.0 } else { 12.0 });
    let card = commands
        .spawn((
            Role::Tile,
            Node {
                flex_direction: FlexDirection::Column,
                min_height: px_fixed(kit.m.tile),
                min_width: px_fixed(0.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
            surfaces::elevation_subcard(),
        ))
        .id();
    decorate_tile_card(commands, card, look, open, pad - 3.0);
    let band = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(6.0),
                padding: UiRect::axes(px_fixed(pad), kit.m.px(7.0)),
                border: UiRect::bottom(px_fixed(1.0)),
                border_radius: BorderRadius::top(px_fixed(tokens::RADIUS_PANEL - 1.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.60)),
            parts::identity_gradient(look.identity),
            Pickable::IGNORE,
        ))
        .id();
    crate::lobby::thumbnails::palette::request(commands, band, look.art.as_ref());
    let title = gallery_title(commands, kit, lang, look, more);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(banner) = look.banner {
        crate::lobby::deck_appearance::banner::attach(commands, band, kit, banner);
    }
    let body = horizontal(commands, kit);
    let width = if phone { 94.0 } else { 103.0 };
    let (picture, credit) = tile_art(commands, kit, lang, look, width);
    let words = details(commands, kit, lang, look);
    commands.entity(body).add_children(&[picture, words]);
    let foot = horizontal(commands, kit);
    commands.entity(foot).add_child(credit);
    if let Some(stats) = stats_label(commands, kit, look, 38, kit.m.small * 0.92) {
        commands.entity(foot).add_child(stats);
    }
    commands.entity(band).add_children(&[title, body, foot]);
    commands.entity(card).add_child(band);
    let inside = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: kit.m.px(7.0),
                padding: UiRect::all(px_fixed(pad)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(blurb) = look.blurb {
        let description = parts::line(
            commands,
            kit,
            &shortened(blurb, 84),
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(inside).add_child(description);
    }
    let badges = parts::row(commands, kit, true);
    for (said, ink) in &look.badges {
        let badge = parts::badge(commands, kit, said, *ink);
        commands.entity(badges).add_child(badge);
    }
    if let Some(rank) = spawn_rank_badge(commands, kit, look) {
        commands.entity(badges).add_child(rank);
    }
    commands.entity(inside).add_child(badges);
    if !actions.is_empty() {
        let row = parts::row(commands, kit, true);
        commands
            .entity(row)
            .entry::<Node>()
            .and_modify(|mut node| node.margin.top = Val::Auto);
        commands.entity(row).add_children(actions);
        commands.entity(inside).add_child(row);
    }
    commands.entity(card).add_child(inside);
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
    crate::lobby::thumbnails::palette::request(commands, card, look.art.as_ref());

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
    let (picture, credit) = tile_art(commands, kit, lang, look, 84.0);
    commands.entity(lead).add_child(picture);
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
    let name = clipped_line(
        commands,
        look.name,
        crate::hud::tf_bold(kit.fonts, kit.m.text * 1.08),
        tokens::INK,
    );
    let minimum = kit.m.px(120.0);
    commands
        .entity(name)
        .entry::<Node>()
        .and_modify(move |mut node| node.min_width = minimum);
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
    if let Some(style) = look.style {
        sub_parts.push(style.text(lang).to_owned());
    }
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
    let sub_row = horizontal(commands, kit);
    let meta = clipped_line(
        commands,
        &sub_parts.join("  ·  "),
        crate::hud::tf(kit.fonts, kit.m.small),
        tokens::MUTED,
    );
    commands.entity(sub_row).add_child(meta);
    commands.entity(info).add_child(sub_row);
    commands.entity(info).add_child(credit);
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
    crate::lobby::thumbnails::palette::request(commands, card, look.art.as_ref());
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
    let (picture, credit) = tile_art(commands, kit, lang, look, 50.0);
    commands.entity(head).add_child(picture);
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
    let row = horizontal(commands, kit);
    let name = clipped_line(
        commands,
        look.name,
        crate::hud::tf_bold(kit.fonts, kit.m.text),
        tokens::INK,
    );
    commands.entity(row).add_child(name);
    commands.entity(words).add_child(row);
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
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(banner) = look.banner {
        crate::lobby::deck_appearance::banner::attach(commands, card, kit, banner);
    }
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
    let foot = horizontal(commands, kit);
    commands.entity(foot).add_child(credit);
    if let Some(style) = look.style {
        let name = controls::label(commands, kit, style.text(lang), kit.m.small, tokens::ACCENT);
        commands.entity(foot).add_child(name);
    }
    commands.entity(card).add_child(foot);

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
