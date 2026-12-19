//! Cards and artwork shared by shelf and seat selection.
#[allow(clippy::wildcard_imports)]
use super::*;

/// A selection grid can live inside a sheet that owns its own actions (e.g.
/// applying a reward). Each row stretches evenly, including long names.
pub(crate) fn choice_grid(commands: &mut Commands, kit: Kit, tiles: &[Entity]) -> Entity {
    let columns = if matches!(
        kit.m.frame,
        crate::shellkit::Frame::Compact | crate::shellkit::Frame::Phone
    ) {
        vec![RepeatedGridTrack::fr(1, 1.0)]
    } else {
        vec![RepeatedGridTrack::minmax(
            GridTrackRepetition::AutoFit,
            MinTrackSizingFunction::Px(kit.m.scaled(304.0)),
            MaxTrackSizingFunction::Fraction(1.0),
        )]
    };
    commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                grid_template_columns: columns,
                column_gap: px_fixed(kit.m.gap),
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(tiles)
        .id()
}

/// A selectable deck for any owner of a sheet. The caller supplies both
/// the action bundle and its own keyboard order, independent of lobby routing.
pub(crate) fn choice_card(
    commands: &mut Commands,
    kit: Kit,
    deck: &DeckSummary,
    selected: bool,
    action: impl Bundle,
) -> Entity {
    deck_tile(
        commands,
        kit,
        kit.lang(),
        deck,
        TileConfig {
            selected,
            enabled: true,
            press: action,
            disabled_hint: None,
            rank_badge: None,
            extra_badge: None,
            compact: kit.m.touch(),
        },
    )
}

/// Renders one rich animated deck tile: artwork / commander image, identity
/// gradient + color pips, format pill, card/sideboard stats, legality/rank
/// badges, and hover sheen/elevation feedback.
pub(crate) fn deck_tile(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    deck: &DeckSummary,
    cfg: TileConfig<'_, impl Bundle>,
) -> Entity {
    paint_tile(commands, kit, lang, deck, cfg, Mode::Choice)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Choice,
    Trigger,
    Locked,
}

/// Opening the picker and reading a locked deck use the same picture and
/// typographic hierarchy as the options inside.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn trigger_card(
    commands: &mut Commands,
    kit: Kit,
    deck: &DeckSummary,
    press: Press,
) -> Entity {
    paint_tile(
        commands,
        kit,
        kit.lang(),
        deck,
        TileConfig {
            selected: false,
            enabled: true,
            press,
            disabled_hint: None,
            rank_badge: None,
            extra_badge: None,
            compact: true,
        },
        Mode::Trigger,
    )
}

/// Passive presentation of the exact snapshot registered for matchmaking.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn locked_card(commands: &mut Commands, kit: Kit, deck: &DeckSummary) -> Entity {
    paint_tile(
        commands,
        kit,
        kit.lang(),
        deck,
        TileConfig {
            selected: false,
            enabled: true,
            press: (),
            disabled_hint: None,
            rank_badge: None,
            extra_badge: Some(StatusBadge {
                icon: Some(glyph::LOCK),
                text: Phrase::RankedChosenDeck.text(kit.lang()).to_owned(),
                color: tokens::GOLD,
            }),
            compact: false,
        },
        Mode::Locked,
    )
}

#[allow(clippy::too_many_lines)]
fn paint_tile(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    deck: &DeckSummary,
    cfg: TileConfig<'_, impl Bundle>,
    mode: Mode,
) -> Entity {
    let extra = if cfg.selected { 1.0 } else { 0.0 };
    let rest_border = if cfg.selected {
        tokens::ACCENT
    } else if !cfg.enabled {
        tokens::DANGER.with_alpha(0.45)
    } else {
        tokens::BORDER
    };
    let tile = commands
        .spawn((
            if mode == Mode::Trigger {
                Role::Button
            } else {
                Role::Tile
            },
            Node {
                width: Val::Percent(100.0),
                min_width: px_fixed(0.0),
                min_height: px_fixed(kit.m.hit),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(6.0),
                align_items: AlignItems::Stretch,
                padding: UiRect::all(px_fixed(
                    (kit.m.scaled(if cfg.compact { 9.0 } else { 11.0 }) - extra).max(2.0),
                )),
                border: UiRect::all(px_fixed(if cfg.selected { 2.0 } else { 1.0 })),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(rest_border),
            Pickable::default(),
            parts::identity_gradient(&deck.identity),
            surfaces::elevation_control(),
        ))
        .id();

    if mode == Mode::Locked {
        commands.entity(tile).insert(Pickable::IGNORE);
    } else if cfg.enabled {
        commands.entity(tile).insert((
            cfg.press,
            Feel::rising_to(Color::NONE, tokens::HOVER),
            FeelBorder {
                rest: rest_border,
                hot: tokens::ACCENT.with_alpha(0.85),
                press: tokens::ACCENT.with_alpha(0.60),
            },
            FeelShadow,
            Sheen,
            crate::shellkit::focus::Current(cfg.selected),
        ));
    } else {
        commands
            .entity(tile)
            .insert(crate::shellkit::controls::Disabled);
        if let Some(hint) = cfg.disabled_hint {
            commands
                .entity(tile)
                .insert(crate::lobby::hint::HoverHint(hint));
        }
    }

    let top = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let art_size = match mode {
        _ if kit.m.touch() || matches!(kit.m.frame, crate::shellkit::Frame::Compact) => 70.,
        Mode::Locked => 112.,
        Mode::Trigger => 92.,
        Mode::Choice => 104.,
    };
    let thumb = deck_thumbnail(commands, kit, deck, art_size);
    commands.entity(top).add_child(thumb);

    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(3.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // Keep the entire name line available to the deck, even in five colours.
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name_node = commands
        .spawn((
            Text::new(&deck.name),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(if cfg.enabled {
                tokens::INK
            } else {
                tokens::MUTED
            }),
            TextLayout::no_wrap(),
            crate::buildui::ElideText::new(&deck.name),
            Node {
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_child(name_node);
    if cfg.selected || mode == Mode::Trigger {
        let grow = parts::grow(commands);
        let check = commands
            .spawn((
                Text::new(
                    if cfg.selected {
                        glyph::CHECK
                    } else {
                        glyph::CHEVRON_DOWN
                    }
                    .to_string(),
                ),
                icon_tf(kit.fonts, kit.m.small),
                TextColor(tokens::ACCENT),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(head).add_children(&[grow, check]);
    }
    commands.entity(words).add_child(head);

    let meta = parts::row(commands, kit, true);
    let format_label = shelf::format_label(lang, &deck.format);
    let format_pill = parts::badge(commands, kit, &format_label, tokens::ACCENT);
    commands.entity(meta).add_child(format_pill);
    if let Some(style) = deck.style.and_then(shelf::portrait::Style::label) {
        let badge = parts::badge(commands, kit, style.text(lang), tokens::INK);
        commands.entity(meta).add_child(badge);
    }

    if !deck.identity.is_empty() || deck.copies > 0 || deck.cards > 0 {
        let identity = if deck.identity.trim().is_empty() {
            "C"
        } else {
            &deck.identity
        };
        let discs = crate::manaui::spawn_identity(
            commands,
            kit.fonts,
            identity,
            kit.m.scaled(19.).max(16.),
            kit.m.px(3.),
        );
        commands.entity(meta).add_child(discs);
    }
    commands.entity(words).add_child(meta);
    let meta = parts::row(commands, kit, true);
    let counts = count_summary(deck, lang);
    if !counts.is_empty() {
        let count_node = parts::marked_line(
            commands,
            kit,
            glyph::LIBRARY,
            &counts,
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(meta).add_child(count_node);
    }
    if let Some(rank) = cfg.rank_badge {
        let rb = parts::badge_with(commands, kit, glyph::TROPHY, rank, tokens::GOLD);
        commands.entity(meta).add_child(rb);
    }
    for status in default_status_badge(deck, lang)
        .into_iter()
        .chain(cfg.extra_badge)
    {
        let sb = match status.icon {
            Some(ic) => parts::badge_with(commands, kit, ic, &status.text, status.color),
            None => parts::badge(commands, kit, &status.text, status.color),
        };
        commands.entity(meta).add_child(sb);
    }
    commands.entity(words).add_child(meta);

    commands.entity(top).add_child(words);
    commands.entity(tile).add_child(top);

    let has_lead =
        !deck.commanders.is_empty() || (mode == Mode::Locked && deck.signature.is_some());
    let art = deck.art();
    if !has_lead && art.is_none() {
        return tile;
    }
    let footer = parts::row(commands, kit, true);
    commands.entity(tile).add_child(footer);
    if let Some(art) = art {
        let credit = parts::art_credit(commands, kit, lang, &art);
        commands.entity(footer).add_child(credit);
    }
    if has_lead {
        let cmd = if deck.commanders.is_empty() {
            deck.signature
                .as_ref()
                .map_or_default(|lead| lead.name.clone())
        } else {
            deck.commanders.join(" · ")
        };
        let line = commands
            .spawn((
                Text::new(&cmd),
                tf_bold(kit.fonts, kit.m.small * 0.94),
                TextColor(tokens::MUTED),
                TextLayout::no_wrap(),
                crate::buildui::ElideText::new(&cmd),
                Node {
                    min_width: px_fixed(0.0),
                    max_width: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(footer).add_child(line);
    }
    tile
}

/// Deck artwork picture when an artist-credited art crop is available, or a
/// stylized format/color crest box so every deck keeps a crisp visual silhouette.
pub(super) fn deck_thumbnail(
    commands: &mut Commands,
    kit: Kit,
    deck: &DeckSummary,
    width: f32,
) -> Entity {
    if let Some(art) = deck.art() {
        return parts::art_picture(commands, kit, &art, width);
    }
    let height = (width * 0.74).round();
    let emblem = if !deck.commanders.is_empty() {
        glyph::CROWN
    } else if deck.format.eq_ignore_ascii_case("highlander") {
        glyph::DIAMOND
    } else {
        glyph::LIBRARY
    };
    commands
        .spawn((
            Node {
                width: kit.m.px(width),
                height: kit.m.px(height),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.75)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(emblem.to_string()),
            icon_tf(kit.fonts, kit.m.head * 0.85),
            TextColor(tokens::ACCENT.with_alpha(0.85)),
            Pickable::IGNORE,
        ))
        .id()
}
