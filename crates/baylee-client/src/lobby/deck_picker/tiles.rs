//! Cards and artwork shared by shelf and seat selection.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::decks::clipped_line;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

/// A selection grid can live inside a sheet that owns its own actions (e.g.
/// applying a reward). Each row stretches evenly, including long names.
pub(crate) fn choice_grid(commands: &mut Commands, kit: Kit, tiles: &[Entity]) -> Entity {
    if let [only] = tiles {
        let maximum = kit.m.px(540.);
        commands
            .entity(*only)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.max_width = maximum;
                node.justify_self = JustifySelf::Center;
            });
    }
    let columns = if matches!(
        kit.m.frame,
        crate::shellkit::Frame::Compact | crate::shellkit::Frame::Phone
    ) {
        vec![RepeatedGridTrack::fr(1, 1.0)]
    } else {
        vec![RepeatedGridTrack::minmax(
            GridTrackRepetition::AutoFit,
            MinTrackSizingFunction::Px(kit.m.scaled(366.0)),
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
                // A tile has a least height of its own, and an ordinary row
                // shrinks to it where the sheet is full: a tile whose mana or
                // league took a second line was cut at its foot.
                grid_auto_rows: vec![GridTrack::max_content()],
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
    league: Option<LeagueMark>,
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
            league,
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
    cfg: TileConfig<impl Bundle>,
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
            league: None,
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
            league: None,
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
    cfg: TileConfig<impl Bundle>,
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

    let art = deck.art();
    crate::lobby::thumbnails::palette::request(commands, tile, art.as_ref());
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

    let narrow = kit.m.touch() || matches!(kit.m.frame, crate::shellkit::Frame::Compact);
    let art_size = match mode {
        _ if narrow => 70.,
        Mode::Locked => 112.,
        Mode::Trigger => 92.,
        Mode::Choice => 108.,
    };
    let thumb = if let Some(art) = art.as_ref() {
        parts::art_picture(commands, kit, art, art_size)
    } else {
        cover(
            commands,
            kit,
            art_size,
            &deck.identity,
            !deck.commanders.is_empty(),
            matches!(deck.format.as_str(), "highlander" | "euhighlander"),
        )
    };
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(3.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let warned = deck.legality.illegal()
        || cfg
            .extra_badge
            .as_ref()
            .is_some_and(|badge| badge.icon == Some(parts::WARNING));
    if warned && cfg.compact {
        let tab = parts::warning_plate(commands, kit);
        commands
            .entity(tab)
            .entry::<Node>()
            .and_modify(|mut node| node.align_self = AlignSelf::Stretch);
        commands.entity(top).add_child(tab);
    }
    commands.entity(top).add_children(&[thumb, words]);
    commands.entity(tile).add_child(top);
    if let Some(mark) = &cfg.league {
        mark.frame(commands, tile);
        if !narrow {
            let mount = commands
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        width: kit.m.px(62.0),
                        height: kit.m.px(70.0),
                        flex_shrink: 0.0,
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(kit.m.px(8.0)),
                        ..default()
                    },
                    BorderColor::all(mark.ink.with_alpha(0.26)),
                    BackgroundColor(tokens::OPAQUE.with_alpha(0.74)),
                    Pickable::IGNORE,
                ))
                .id();
            let medal = mark.medal(commands, kit, 54.);
            commands.entity(mount).add_child(medal);
            commands.entity(top).add_child(mount);
        }
    }

    let head = rail(commands, kit, false);
    let name = clipped_line(
        commands,
        &deck.name,
        tf_bold(kit.fonts, kit.m.text),
        if cfg.enabled {
            tokens::INK
        } else {
            tokens::MUTED
        },
    );
    commands.entity(head).add_child(name);
    let format = rail(commands, kit, true);
    let format_label = shelf::format_label(lang, &deck.format);
    let format_pill = parts::badge(commands, kit, &format_label, tokens::ACCENT);
    commands.entity(format).add_child(format_pill);
    if let Some(style) = deck.style.and_then(shelf::portrait::Style::label) {
        let label = parts::line(commands, kit, style.text(lang), kit.m.small, tokens::INK);
        commands.entity(format).add_child(label);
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
            kit.m.scaled(18.).max(16.),
            kit.m.px(3.),
        );
        // Long names retain the full title line on smaller screens.
        let row = if narrow || mode != Mode::Choice || (cfg.league.is_some() && identity.len() > 2)
        {
            format
        } else {
            head
        };
        commands.entity(row).add_child(discs);
    }
    if cfg.selected || mode == Mode::Trigger {
        let check = commands
            .spawn((
                Node {
                    width: kit.m.px(19.),
                    height: kit.m.px(19.),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(if cfg.selected {
                    tokens::ACCENT
                } else {
                    Color::NONE
                }),
                Pickable::IGNORE,
            ))
            .with_child((
                Text::new(
                    if cfg.selected {
                        glyph::CHECK
                    } else {
                        glyph::CHEVRON_DOWN
                    }
                    .to_string(),
                ),
                icon_tf(kit.fonts, kit.m.small * 0.84),
                TextColor(if cfg.selected {
                    tokens::OPAQUE
                } else {
                    tokens::ACCENT
                }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(head).add_child(check);
    }

    let meta = rail(commands, kit, true);
    let counts = count_summary(deck, lang);
    if !counts.is_empty() {
        let line = parts::marked_line(
            commands,
            kit,
            glyph::LIBRARY,
            &counts,
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(meta).add_child(line);
    }
    if let Some(status) = default_status_badge(deck, lang) {
        let tag = status_line(commands, kit, status);
        commands.entity(meta).add_child(tag);
    }
    commands.entity(words).add_children(&[head, format, meta]);

    let lead = if deck.commanders.is_empty() {
        deck.signature
            .as_ref()
            .filter(|_| mode == Mode::Locked || (mode == Mode::Choice && art.is_none()))
            .map(|s| s.name.clone())
    } else {
        Some(deck.commanders.join(" · "))
    };
    if lead.is_none() && art.is_none() && cfg.league.is_none() && cfg.extra_badge.is_none() {
        return tile;
    }

    // The credit and commander share a baseline independent of thumbnail loading.
    let footer = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(10.),
                row_gap: kit.m.px(4.),
                border: UiRect::top(px_fixed(1.)),
                padding: UiRect::top(kit.m.px(5.)),
                ..default()
            },
            BorderColor::all(tokens::INK.with_alpha(0.13)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(tile).add_child(footer);
    if let Some(art) = &art {
        let credit = parts::art_credit(commands, kit, lang, art);
        commands.entity(footer).add_child(credit);
    }
    let has_lead = lead.is_some();
    if let Some(lead) = lead {
        let font = tf_bold(kit.fonts, kit.m.small);
        let line = clipped_line(commands, &lead, font, tokens::MUTED);
        // Room for a name to be recognised by, or a line of its own.
        let least = kit.m.px(128.);
        commands
            .entity(line)
            .entry::<Node>()
            .and_modify(move |mut node| node.min_width = least);
        commands.entity(footer).add_child(line);
    }
    if let Some(mark) = cfg.league {
        if !has_lead && art.is_none() {
            let spacer = parts::grow(commands);
            commands.entity(footer).add_child(spacer);
        }
        let rank = rail(commands, kit, false);
        if narrow {
            let medal = mark.medal(commands, kit, 32.);
            commands.entity(rank).add_child(medal);
        }
        let label = parts::line(commands, kit, &mark.label, kit.m.small, mark.ink);
        commands.entity(rank).add_child(label);
        commands.entity(footer).add_child(rank);
    }
    if let Some(status) = cfg.extra_badge {
        let line = status_line(commands, kit, status);
        commands.entity(footer).add_child(line);
    }
    tile
}

fn status_line(commands: &mut Commands, kit: Kit, status: StatusBadge) -> Entity {
    match status.icon {
        Some(icon) => {
            parts::marked_line(commands, kit, icon, &status.text, kit.m.small, status.color)
        }
        None => parts::line(commands, kit, &status.text, kit.m.small, status.color),
    }
}

fn rail(commands: &mut Commands, kit: Kit, wrap: bool) -> Entity {
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(9.),
                row_gap: kit.m.px(3.),
                flex_wrap: if wrap {
                    FlexWrap::Wrap
                } else {
                    FlexWrap::NoWrap
                },
                min_width: px_fixed(0.),
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}
