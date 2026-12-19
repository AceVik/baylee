//! The three shelf views share the same actions, ranks and deck identity.
#[allow(clippy::wildcard_imports)] // the shelf's own vocabulary
use super::*;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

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
/// The clipping cell takes the room its row leaves, and the ellipsis is
/// measured against that cell.
pub(in crate::lobby) fn clipped_line(
    commands: &mut Commands,
    text: &str,
    font: TextFont,
    ink: Color,
) -> Entity {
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

/// A flexible column beside a picture or medal. It never forces a tile wider
/// when a translated label or a long signature arrives.
fn column(commands: &mut Commands, kit: Kit, gap: f32) -> Entity {
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                justify_content: JustifyContent::Center,
                row_gap: kit.m.px(gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

fn signature(commands: &mut Commands, kit: Kit, look: &TileLook) -> Entity {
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
        look.subtitle.as_deref().unwrap_or(&look.meta),
        crate::hud::tf(kit.fonts, kit.m.small * 1.06),
        tokens::INK.with_alpha(0.9),
    );
    commands.entity(row).add_child(sub);
    row
}

fn details(commands: &mut Commands, kit: Kit, lang: Lang, look: &TileLook) -> Entity {
    let words = column(commands, kit, 6.0);
    if let Some((format, ink)) = look.badges.first() {
        // Even a long localized format must stay readable. "Baylee" and
        // "European" describe different Highlander rules.
        let size = if format.chars().count() > 11 {
            kit.m.small
        } else {
            kit.m.text
        };
        let text = commands
            .spawn((
                Text::new(format),
                crate::hud::tf_bold(kit.fonts, size),
                TextColor(*ink),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(words).add_child(text);
    }
    if !look.identity.is_empty() {
        let mana = parts::identity_discs(commands, kit, look.identity);
        commands.entity(words).add_child(mana);
    }
    if let Some(style) = look.style {
        let row = horizontal(commands, kit);
        let name = clipped_line(
            commands,
            style.text(lang),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            tokens::INK,
        );
        commands.entity(row).add_child(name);
        commands.entity(words).add_child(row);
    }
    if look.subtitle.is_some() {
        let meta = parts::line(commands, kit, &look.meta, kit.m.small, tokens::MUTED);
        commands.entity(words).add_child(meta);
    }
    words
}

/// Separate the competitive standing from the local play milestone. Only a
/// recorded standing earns a league medal. The cup and its tooltip always
/// describe this deck's own games, even when both ranks happen to match.
fn record(commands: &mut Commands, kit: Kit, look: &TileLook) -> Option<Entity> {
    if look.league.is_none() && look.rank_badge.is_none() && look.stats_line.is_none() {
        return None;
    }
    let row = horizontal(commands, kit);
    // Both records share the same three baselines. Replacing the neutral
    // statistics heading never moves the local milestone or toolbar.
    let gap = kit.m.px(10.0);
    commands
        .entity(row)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.column_gap = gap;
        });
    let words = column(commands, kit, 2.0);
    let (emblem, heading, ink) = if let Some(mark) = look.league.as_ref() {
        (
            mark.medal(commands, kit, 48.0),
            mark.label.as_str(),
            mark.ink,
        )
    } else {
        (
            glyph_disc(commands, kit, '\u{f201}', 48.0, kit.m.text, tokens::MUTED),
            Phrase::BuildTabStats.text(kit.lang()),
            tokens::INK,
        )
    };
    let label = commands
        .spawn((
            Text::new(heading),
            crate::hud::tf_bold(kit.fonts, kit.m.text * 0.94),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(words).add_child(label);
    commands.entity(row).add_child(emblem);
    if let Some((label, ink, tooltip)) = &look.rank_badge {
        let tier = parts::marked_line(commands, kit, CUP, label, kit.m.small, *ink);
        commands.entity(tier).insert((
            Pickable::default(),
            crate::lobby::hint::HoverHint(tooltip.clone()),
        ));
        commands.entity(words).add_child(tier);
    }
    if let Some((stats, ink)) = &look.stats_line {
        let label = parts::line(commands, kit, stats, kit.m.small, *ink);
        commands.entity(words).add_child(label);
    }
    commands.entity(row).add_child(words);
    Some(row)
}

/// Warnings and organizer labels may contain full card names. Keep their ink
/// and allow them to wrap rather than hiding a gateway block behind an ellipsis.
fn tags(commands: &mut Commands, kit: Kit, parent: Entity, badges: &[(String, Color)]) {
    for (said, ink) in badges {
        let badge = parts::line(commands, kit, said, kit.m.small, *ink);
        commands.entity(badge).insert(Role::Tag);
        commands.entity(parent).add_child(badge);
    }
}

/// Anchor the record and controls together. A neighbour's banner, folder
/// labels or warning can increase the row height without moving either
/// baseline relative to the bottom of the card.
fn footer(commands: &mut Commands, kit: Kit, card: Entity, look: &TileLook, actions: &[Entity]) {
    let margin = if let Some(record) = record(commands, kit, look) {
        commands
            .entity(record)
            .entry::<Node>()
            .and_modify(|mut n| n.margin.top = Val::Auto);
        commands.entity(card).add_child(record);
        UiRect::default()
    } else {
        UiRect::top(Val::Auto)
    };
    if actions.is_empty() {
        return;
    }
    let row = commands
        .spawn((
            Node {
                margin,
                padding: UiRect::top(kit.m.px(8.0)),
                border: UiRect::top(px_fixed(1.0)),
                column_gap: kit.m.px(9.0),
                row_gap: kit.m.px(4.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.5)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(actions);
    commands.entity(card).add_child(row);
}

/// The picture has a fixed aspect ratio. Its separate credit can take all
/// remaining width without ever pushing tags or controls to a new line.
fn gallery_body(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    look: &TileLook,
) -> (Entity, Entity) {
    let phone = kit.m.frame == ShellFrame::Phone;
    let body = horizontal(commands, kit);
    let width = if phone { 96.0 } else { 138.0 };
    let (picture, credit) = tile_art(commands, kit, lang, look, width);
    let words = details(commands, kit, lang, look);
    if phone {
        let min_width = kit.m.px(106.0);
        commands
            .entity(words)
            .entry::<Node>()
            .and_modify(move |mut n| n.min_width = min_width);
    }
    let gap = kit.m.px(if phone { 6.0 } else { 12.0 });
    commands
        .entity(body)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.column_gap = gap;
            node.row_gap = gap;
            if phone {
                node.flex_wrap = FlexWrap::Wrap;
            }
        });
    commands.entity(body).add_children(&[picture, words]);
    let foot = horizontal(commands, kit);
    commands
        .entity(credit)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = px(0);
        });
    commands.entity(foot).add_child(credit);
    (body, foot)
}

/// One full line each for the deck name and its commander or signature.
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
    let pad = kit.m.scaled(if phone { 8.0 } else { 14.0 });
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
                padding: UiRect::axes(px_fixed(pad), kit.m.px(10.0)),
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
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(banner) = look.banner {
        crate::lobby::deck_appearance::banner::attach(commands, band, kit, banner);
    }
    let title = gallery_title(commands, kit, lang, look, more);
    let sub = signature(commands, kit, look);
    let (body, foot) = gallery_body(commands, kit, lang, look);
    // Keep the artist on the left and a short legality notice on the
    // right. Additional tags start a separate wrapping row.
    let extras = look.badges.get(1..).unwrap_or_default();
    let beside_credit = !phone && matches!(extras, [(label, _)] if label.chars().count() <= 15);
    if beside_credit {
        tags(commands, kit, foot, extras);
    }
    commands
        .entity(band)
        .add_children(&[title, sub, body, foot]);
    commands.entity(card).add_child(band);
    let inside = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: kit.m.px(8.0),
                padding: UiRect::axes(px_fixed(pad), kit.m.px(10.0)),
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
    if !beside_credit && !extras.is_empty() {
        let badges = parts::row(commands, kit, true);
        tags(commands, kit, badges, extras);
        commands.entity(inside).add_child(badges);
    }
    footer(commands, kit, inside, look, actions);
    commands.entity(card).add_child(inside);
    card
}

fn compact_badges(commands: &mut Commands, kit: Kit, look: &TileLook, row: Entity) {
    if let Some((said, ink)) = look.badges.first() {
        let badge = parts::badge(commands, kit, said, *ink);
        commands.entity(row).add_child(badge);
        tags(commands, kit, row, &look.badges[1..]);
    }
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
    let narrow = !matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast);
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
                flex_wrap: if narrow {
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
                min_width: kit.m.px(242.0),
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // The artist has the last full line beside the illustration.
    let (picture, credit) = tile_art(commands, kit, lang, look, 104.0);
    commands.entity(lead).add_child(picture);
    let info = column(commands, kit, 4.0);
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
    compact_badges(commands, kit, look, title_row);
    commands.entity(info).add_child(title_row);

    let mut sub_parts = Vec::new();
    if let Some(style) = look.style {
        sub_parts.push(style.text(lang).to_owned());
    }
    if let Some(sub) = &look.subtitle {
        sub_parts.push(shortened(sub, 48));
    }
    sub_parts.push(look.meta.clone());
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

    if let Some(record) = record(commands, kit, look) {
        let width = kit.m.px(256.0);
        commands
            .entity(record)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.width = width;
                n.max_width = percent(100);
                n.flex_shrink = 0.0;
            });
        commands.entity(card).add_child(record);
    }

    let row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                row_gap: kit.m.px(4.0),
                flex_wrap: FlexWrap::Wrap,
                max_width: percent(100),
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
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(banner) = look.banner {
        crate::lobby::deck_appearance::banner::attach(commands, card, kit, banner);
    }
    let title = gallery_title(commands, kit, lang, look, more);
    let head = horizontal(commands, kit);
    let (picture, credit) = tile_art(commands, kit, lang, look, 68.0);
    let info = column(commands, kit, 3.0);
    if !look.identity.is_empty() {
        let discs = parts::identity_discs(commands, kit, look.identity);
        commands.entity(info).add_child(discs);
    }
    let meta = parts::line(commands, kit, &look.meta, kit.m.small, tokens::MUTED);
    commands.entity(info).add_child(meta);
    commands.entity(head).add_children(&[picture, info]);
    commands.entity(card).add_children(&[title, head, credit]);
    let badges = parts::row(commands, kit, true);
    compact_badges(commands, kit, look, badges);
    if let Some(style) = look.style {
        let name = controls::label(commands, kit, style.text(lang), kit.m.small, tokens::INK);
        commands.entity(badges).add_child(name);
    }
    commands.entity(card).add_child(badges);
    footer(commands, kit, card, look, actions);
    card
}
