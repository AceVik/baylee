//! One saved gateway's row.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;

/// One saved gateway:
/// ```text
///  ● [!] Name [Last used]                        [v0.1.1-beta.3b] [bin]
///        address · 2 Games · 1 Open              [   P3 · V40   ]
/// ```
/// A slimmer, structured two-line button showing the warning prefix, operator's
/// name, and recency badge on the top line, the address and live stats on the
/// subtitle line, and the two-line version/protocol pill + centered delete
/// button on the right.
fn style_gateway_control(
    commands: &mut Commands,
    control: Entity,
    metrics: Metrics,
    lang: Lang,
    marked: bool,
    enabled: bool,
) {
    let look = metrics.hour.look();
    let right_pad = bin_side(metrics) + 16.0;
    let rest_bg = if marked {
        look.plate.row[2]
    } else {
        look.plate.row[0]
    };
    let hot_bg = look.plate.row[1];
    let rest_border = if marked { look.accent } else { look.plate.rim };
    commands
        .entity(control)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.flex_grow = 1.0;
            node.min_width = px(0);
            node.min_height = px(row_height(metrics));
            node.align_items = AlignItems::Center;
            node.column_gap = px(10);
            node.border = UiRect::all(px(1));
            node.border_radius = BorderRadius::all(px(8));
            node.padding = UiRect {
                left: px(12),
                right: px(right_pad),
                top: px(5),
                bottom: px(5),
            };
        });
    commands
        .entity(control)
        .insert((BackgroundColor(rest_bg), BorderColor::all(rest_border)));
    if enabled {
        commands.entity(control).insert((
            crate::shellkit::controls::button_surface_gradient(
                look,
                if marked {
                    crate::shellkit::controls::Weight::Primary
                } else {
                    crate::shellkit::controls::Weight::Secondary
                },
                false,
            ),
            crate::shellkit::surfaces::elevation_control(),
            crate::ambience::Feel::tinting_to(rest_bg, hot_bg),
            crate::ambience::FeelBorder {
                rest: rest_border,
                hot: look.accent.with_alpha(0.95),
                press: look.accent,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::secondary(look),
        ));
    } else {
        commands.entity(control).insert((
            crate::shellkit::surfaces::elevation_control_disabled(),
            super::hint::HoverHint(Phrase::VeilTalking.text(lang).to_string()),
        ));
    }
}

/// A private Central shelf read can continue while the player browses hosts.
pub(super) fn picker_ready(state: &LobbyState) -> bool {
    let busy = if state.central_ready() {
        state.central_admitting()
    } else {
        state.lobby.busy()
    };
    !busy && state.adding.is_none()
}

pub(super) fn gateway_row(
    commands: &mut Commands,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
    index: usize,
    url: &str,
) -> Entity {
    let lang = state.lobby.lang();
    let look = metrics.hour.look();
    let words = row_words(look, url, state.probes.get(url), lang);
    let enabled = picker_ready(state);
    let marked = state.gateway_cursor == Some(index);
    let last_used = index == 0 && state.uses.of(url).count > 0;
    let rest_bg = if marked {
        look.plate.row[2]
    } else {
        look.plate.row[0]
    };
    let control = button(
        commands,
        fonts,
        metrics,
        "",
        Press::Front(FrontPress::SelectGateway(index)),
        rest_bg,
        enabled,
    );
    style_gateway_control(commands, control, metrics, lang, marked, enabled);

    let dot = reach_dot(commands, &words);
    commands.entity(dot).insert(passes_presses());
    let status = commands
        .spawn((
            Node {
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(status).add_child(dot);

    let texts = row_texts(commands, fonts, metrics, lang, &words, last_used);
    let side = version_pill(commands, fonts, metrics, &words);
    commands
        .entity(control)
        .add_children(&[status, texts, side]);

    let row = commands
        .spawn((
            Node {
                width: percent(100),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let delete_btn = bin(commands, fonts, metrics, lang, index, enabled);
    commands.entity(row).add_children(&[control, delete_btn]);
    row
}

fn version_pill(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: Metrics,
    words: &RowWords,
) -> Entity {
    let side = commands
        .spawn((
            Node {
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(1),
                padding: UiRect::axes(px(8), px(3)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            // Dark, so that the ink that says something is read on a lit row.
            BackgroundColor(metrics.hour.look().plate.well),
            BorderColor::all(words.ink.with_alpha(0.35)),
            super::hint::HoverHint(words.version_in_full.clone()),
            passes_presses(),
        ))
        .id();
    let version = commands
        .spawn((
            Text::new(words.version.clone()),
            crate::hud::tf_bold(fonts, (metrics.small - 0.5).max(10.5)),
            TextColor(words.ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(side).add_child(version);
    if let Some(proto) = &words.protocol_tag {
        let proto_line = commands
            .spawn((
                Text::new(proto.clone()),
                tf(fonts, (metrics.small - 2.0).max(9.0)),
                TextColor(words.ink.with_alpha(0.85)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(side).add_child(proto_line);
    }
    side
}

/// Whether a gateway answered, as a dot that says so when pointed at.
fn reach_dot(commands: &mut Commands, words: &RowWords) -> Entity {
    commands
        .spawn((
            Node {
                width: px(8),
                height: px(8),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(words.reach),
            super::hint::HoverHint(words.reach_said.clone()),
        ))
        .id()
}

fn row_badge(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: Metrics,
    text: &str,
    ink: Color,
) -> Entity {
    let pill = commands
        .spawn((
            Node {
                padding: UiRect::axes(px(6), px(1)),
                border_radius: BorderRadius::all(px(8)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(ink.with_alpha(0.16)),
            Pickable::IGNORE,
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(text.to_string()),
            tf(fonts, (metrics.small - 1.0).max(10.0)),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(pill).add_child(label);
    pill
}

/// A row's warning prefix, name, and recency badge over its address and live stats.
fn row_texts(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: Metrics,
    lang: Lang,
    words: &RowWords,
    last_used: bool,
) -> Entity {
    let texts = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(1),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let top_line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(6),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(mark) = mark_cell(commands, words, fonts, metrics, lang) {
        commands.entity(top_line).add_child(mark);
    }
    let title = commands
        .spawn((
            Text::new(words.title.clone()),
            crate::hud::tf_bold(fonts, metrics.text),
            TextColor(metrics.hour.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(top_line).add_child(title);
    if last_used {
        let used = row_badge(
            commands,
            fonts,
            metrics,
            Phrase::GatewayLastUsedBadge.text(lang),
            metrics.hour.look().muted,
        );
        commands.entity(top_line).add_child(used);
    }
    commands.entity(texts).add_child(top_line);

    let sub_line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(6),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(address) = &words.address {
        let address = commands
            .spawn((
                Text::new(address.clone()),
                tf(fonts, metrics.small),
                TextColor(metrics.hour.look().muted),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(sub_line).add_child(address);
    }
    if let Some((online, waiting, running)) = words.stats {
        let online = online.map_or_else(|| "—".to_owned(), |count| lang.grouped(count.into()));
        let stats_text = format!(
            "· {} · {}: {waiting} · {}: {running}",
            Phrase::GatewayOnlineCount.fill(lang, &[&online]),
            Phrase::GatewayWaitingTables.text(lang),
            Phrase::GatewayRunningGames.text(lang)
        );
        let stats_label = commands
            .spawn((
                Text::new(stats_text),
                tf(fonts, (metrics.small - 0.5).max(10.0)),
                TextColor(metrics.hour.look().muted),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(sub_line).add_child(stats_label);
    } else if !words.detail.is_empty() {
        let detail = commands
            .spawn((
                Text::new(words.detail.clone()),
                tf(fonts, metrics.small),
                TextColor(words.ink.with_alpha(0.9)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(sub_line).add_child(detail);
    }
    commands.entity(texts).add_child(sub_line);
    texts
}

/// Hover without hold: pointing explains the thing, and a press goes on to
/// the row under it.
fn passes_presses() -> Pickable {
    Pickable {
        should_block_lower: false,
        is_hoverable: true,
    }
}

/// A row's bin, vertically centered on the right edge of the row: asks, then
/// removes the gateway from this device's list.
fn bin(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: Metrics,
    lang: Lang,
    index: usize,
    enabled: bool,
) -> Entity {
    let side = bin_side(metrics);
    let holder = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                bottom: px(0),
                right: px(8),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let bin = commands
        .spawn((
            Node {
                width: px(side),
                height: px(side),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            super::hint::HoverHint(if enabled {
                Phrase::ForgetGateway.text(lang).to_string()
            } else {
                Phrase::VeilTalking.text(lang).to_string()
            }),
        ))
        .id();
    if enabled {
        commands.entity(bin).insert((
            Press::Front(FrontPress::ForgetGateway(index)),
            crate::ambience::Feel::tinting_to(Color::NONE, palette::DANGER.with_alpha(0.22)),
        ));
    } else {
        commands.entity(bin).insert((
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            crate::shellkit::controls::Disabled,
        ));
    }
    let glyph = commands
        .spawn((
            Text::new(BIN_GLYPH.to_string()),
            crate::hud::icon_tf(fonts, metrics.small),
            TextColor(metrics.hour.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(bin).add_child(glyph);
    commands.entity(holder).add_child(bin);
    holder
}

/// The warning mark prefix before the gateway name, or nothing when
/// this client and the gateway agree.
fn mark_cell(
    commands: &mut Commands,
    words: &RowWords,
    fonts: &UiFonts,
    metrics: Metrics,
    lang: Lang,
) -> Option<Entity> {
    let warning = words.warning?;
    let cell = commands
        .spawn((
            Node {
                min_width: px(16),
                min_height: px(16),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            super::hint::HoverHint(warning.explain(lang)),
            passes_presses(),
        ))
        .id();
    let glyph = commands
        .spawn((
            Text::new(WARNING_GLYPH.to_string()),
            crate::hud::icon_tf(fonts, metrics.small),
            TextColor(words.ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cell).add_child(glyph);
    Some(cell)
}

/// Font Awesome's triangle-exclamation.
pub(in crate::lobby) const WARNING_GLYPH: char = '\u{f071}';

/// Font Awesome's trash-can.
const BIN_GLYPH: char = '\u{f2ed}';
