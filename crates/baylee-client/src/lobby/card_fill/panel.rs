//! The card-image download popover.

#[allow(clippy::wildcard_imports)] // the card fill's own vocabulary
use super::*;
use bevy::picking::{hover::HoverMap, pointer::PointerId};

pub(super) const SAMPLES: usize = 24;

#[derive(Default)]
pub(in crate::lobby) struct OpenPanel {
    drawn: Option<(Entity, ShellMetrics, Lang, bool)>,
    hover_since: Option<f64>,
    hover_until: f64,
}

/// A single root outside the lobby tree. Feed notices, match-list updates and
/// download readings can all arrive while the player has the panel open.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // Shell sizing and input resources.
pub(in crate::lobby) fn stand_panel(
    mut commands: Commands,
    state: Res<LobbyState>,
    phase: Res<State<DuelPhase>>,
    destination: Option<Res<State<crate::lobby::destination::Destination>>>,
    fonts: Option<Res<UiFonts>>,
    windows: Query<&Window>,
    (ui, input, settings): (
        Option<Res<UiScale>>,
        Res<crate::shellkit::InputClass>,
        Option<Res<crate::settings::ClientSettings>>,
    ),
    marks: Query<&Node, With<FillMark>>,
    hovers: Option<Res<HoverMap>>,
    time: Res<Time<bevy::time::Real>>,
    mut panel: Local<OpenPanel>,
) {
    let menu = state.header_menu;
    let clicked = menu == Some(header::HeaderMenu::CardFill);
    let now = time.elapsed_secs_f64();
    let allowed = *phase.get() == DuelPhase::Closed
        && !crate::lobby::destination::away(destination)
        && (header::wears_header(&state) || matches!(state.lobby.screen(), Screen::Build));
    let hover_allowed = allowed
        && menu.is_none()
        && !state.front_menu
        && state.menu.is_none()
        && state.build.menu.is_none()
        && state.confirmation.is_none();
    if hover_allowed
        && hovers
            .as_ref()
            .and_then(|map| map.0.get(&PointerId::Mouse))
            .is_some_and(|targets| {
                targets
                    .keys()
                    .any(|&e| marks.get(e).is_ok_and(|n| n.display != Display::None))
            })
    {
        panel.hover_since.get_or_insert(now);
        panel.hover_until = now + 0.12;
    } else if !hover_allowed || now >= panel.hover_until {
        panel.hover_since = None;
    }
    let hovered = panel.hover_since.is_some_and(|since| now - since >= 0.22);
    let desired = fonts
        .as_deref()
        .filter(|_| allowed && (clicked || hovered))
        .map(|fonts| {
            let (width, height) = windows.iter().next().map_or((1280.0, 800.0), |window| {
                crate::hud::scale::desktop_dimensions(window, ui.as_deref())
            });
            let step = settings
                .as_ref()
                .map_or_else(Default::default, |s| s.text_size);
            let metrics = header::kit_metrics(width, height, step, *input);
            (fonts, metrics, state.lobby.lang())
        });
    if panel.drawn.is_some_and(|(_, metrics, lang, interactive)| {
        desired.is_some_and(|(_, m, l)| (metrics, lang, interactive) == (m, l, clicked))
    }) {
        return;
    }
    if let Some((entity, ..)) = panel.drawn.take() {
        commands.entity(entity).try_despawn();
    }
    if let Some((fonts, m, lang)) = desired {
        let kit = Kit {
            fonts,
            m,
            language: lang,
        };
        let entity = header::popover(
            &mut commands,
            &state,
            kit,
            header::HeaderMenu::CardFill,
            clicked,
        );
        panel.drawn = Some((entity, m, lang, clicked));
    }
}

#[derive(Component)]
pub(in crate::lobby) struct Action(FillButtons);

#[derive(Component)]
pub(in crate::lobby) struct SpeedSample(usize);

#[derive(Component)]
pub(in crate::lobby) struct StorageMeter;

#[allow(clippy::type_complexity)] // Update all three kinds of chart and action nodes together.
pub(in crate::lobby) fn update_panel(
    board: Res<FillBoard>,
    fresh: Query<(), Added<SpeedSample>>,
    mut nodes: Query<
        (
            &mut Node,
            Option<&Action>,
            Option<&SpeedSample>,
            Has<StorageMeter>,
        ),
        Or<(With<Action>, With<SpeedSample>, With<StorageMeter>)>,
    >,
) {
    if nodes.is_empty() || (!board.is_changed() && fresh.is_empty()) {
        return;
    }
    let progress = &board.progress;
    let top = board.speeds.iter().copied().max().unwrap_or(0).max(1);
    let buttons = FillButtons::of(progress.status);
    for (mut node, action, sample, storage) in &mut nodes {
        if let Some(action) = action {
            let display = if action.0 == buttons {
                Display::Flex
            } else {
                Display::None
            };
            if node.display != display {
                node.display = display;
            }
        } else if let Some(sample) = sample {
            let height = meter(board.speeds[sample.0], top);
            if node.height != height {
                node.height = height;
            }
        } else if storage {
            let width = meter(progress.cached.unwrap_or(0), progress.budget);
            if node.width != width {
                node.width = width;
            }
        }
    }
}

fn meter(amount: u64, capacity: u64) -> Val {
    let share = amount
        .min(capacity)
        .saturating_mul(1000)
        .checked_div(capacity)
        .unwrap_or(0);
    Val::Percent(f32::from(u16::try_from(share).unwrap_or(1000)) / 10.0)
}

fn popover_readout_text(
    commands: &mut Commands,
    kit: Kit,
    readout: Readout,
    ink: Color,
    size: f32,
    bold: bool,
) -> Entity {
    let font = if bold {
        crate::hud::tf_bold(kit.fonts, size)
    } else {
        crate::hud::tf(kit.fonts, size)
    };
    commands
        .spawn((
            readout,
            Text::new(""),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Node {
                min_width: px_fixed(0.0),
                ..default()
            },
            font,
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

fn metric_line(
    commands: &mut Commands,
    kit: Kit,
    icon_glyph: char,
    title: &str,
    readout: Readout,
) -> Entity {
    let m = kit.m;
    let line = commands
        .spawn((
            Node {
                width: percent(100),
                min_height: m.px(19.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let label_row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: m.px(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(icon_glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, m.small * 0.90),
            TextColor(tokens::ACCENT.with_alpha(0.85)),
            Node {
                width: m.px(14.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let cap = commands
        .spawn((
            Text::new(title.to_owned()),
            crate::hud::tf(kit.fonts, m.small * 0.84),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(label_row).add_children(&[icon, cap]);
    let val = popover_readout_text(commands, kit, readout, tokens::INK, m.small * 0.98, true);
    commands.entity(line).add_children(&[label_row, val]);
    line
}

/// Rich dropdown popover opened when clicking the header's cache-warmup indicator.
#[allow(clippy::too_many_lines)]
pub(in crate::lobby) fn popover(
    commands: &mut Commands,
    lang: Lang,
    kit: Kit,
    interactive: bool,
) -> Entity {
    let m = kit.m;
    let root = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // Title and live status sit at the top while charts and values change.
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let left_col = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: m.px(2.0),
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = panel_label(
        commands,
        kit,
        Phrase::CardFillPanelTitle.text(lang),
        tokens::INK,
        true,
    );
    let status = popover_readout_text(
        commands,
        kit,
        Readout::Status,
        tokens::ACCENT,
        m.small,
        true,
    );
    let round_line = popover_readout_text(
        commands,
        kit,
        Readout::RoundShort,
        tokens::MUTED,
        m.small * 0.86,
        false,
    );
    commands
        .entity(left_col)
        .add_children(&[title, status, round_line]);

    let badge = commands
        .spawn((
            Node {
                padding: UiRect::axes(m.px(8.0), m.px(3.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::ACCENT.with_alpha(0.14)),
            BorderColor::all(tokens::ACCENT.with_alpha(0.42)),
            Pickable::IGNORE,
        ))
        .id();
    let pct = popover_readout_text(
        commands,
        kit,
        Readout::Percent,
        tokens::ACCENT,
        m.small * 0.94,
        true,
    );
    commands.entity(pct).insert((
        TextLayout::new(Justify::Center, LineBreak::NoWrap),
        Node {
            min_width: m.px(40.0),
            ..default()
        },
    ));
    commands.entity(badge).add_child(pct);
    commands.entity(head).add_children(&[left_col, badge]);

    // Progress bar
    let track = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: m.px(7.0),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::TRACK_OFF),
            Pickable::IGNORE,
        ))
        .id();
    let filled = commands
        .spawn((
            FillBar,
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(filled);

    let center = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: if kit.m.frame == crate::shellkit::Frame::Phone {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                column_gap: m.px(15.0),
                row_gap: m.px(7.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let facts = commands
        .spawn((
            Node {
                flex_basis: m.px(187.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: m.px(2.0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let t_cards = metric_line(
        commands,
        kit,
        crate::hud::glyph::LIBRARY,
        Phrase::CardFillTileCards.text(lang),
        Readout::CountPair,
    );
    let t_speed = metric_line(
        commands,
        kit,
        crate::hud::glyph::ENERGY,
        Phrase::CardFillTileSpeed.text(lang),
        Readout::Speed,
    );
    let t_done = metric_line(
        commands,
        kit,
        crate::hud::glyph::DOWNLOAD,
        Phrase::CardFillTileDownloaded.text(lang),
        Readout::DownloadedSize,
    );
    let t_active = metric_line(
        commands,
        kit,
        crate::hud::glyph::CLOCK,
        Phrase::CardFillTileActive.text(lang),
        Readout::ActiveTime,
    );
    let t_left = metric_line(
        commands,
        kit,
        crate::hud::glyph::CLOCK,
        Phrase::CardFillTileRemaining.text(lang),
        Readout::RemainingTime,
    );
    let t_missing = metric_line(
        commands,
        kit,
        crate::hud::glyph::ZONES,
        Phrase::CardFillTileMissing.text(lang),
        Readout::Missing,
    );
    commands
        .entity(facts)
        .add_children(&[t_cards, t_speed, t_left, t_done, t_active, t_missing]);

    let chart = speed_chart(commands, kit, lang);
    let storage = storage(commands, kit);
    commands.entity(center).add_children(&[chart, facts]);
    commands
        .entity(root)
        .add_children(&[head, track, center, storage]);
    let footer = if interactive {
        actions(commands, kit, lang)
    } else {
        panel_label(
            commands,
            kit,
            Phrase::CardFillPanelActions.text(lang),
            tokens::MUTED,
            false,
        )
    };
    commands.entity(root).add_child(footer);
    root
}

fn actions(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let m = kit.m;
    let actions_row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                column_gap: m.px(8.0),
                padding: UiRect::top(m.px(2.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    for (show_for, words, action) in [
        (FillButtons::Going, Phrase::CardFillPause, FillPress::Pause),
        (
            FillButtons::Paused,
            Phrase::CardFillResume,
            FillPress::Pause,
        ),
        (
            FillButtons::Stopped,
            Phrase::CardFillTryAgain,
            FillPress::TryAgain,
        ),
    ] {
        let pause_btn = controls::button(
            commands,
            kit,
            words.text(lang),
            Weight::Secondary,
            controls::Live::Yes,
            None,
            Press::Settings(SettingsPress::Fill(action)),
        );
        commands
            .entity(pause_btn)
            .insert(Action(show_for))
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.flex_grow = 1.0;
                n.flex_basis = px_fixed(0.0);
                n.min_height = m.px(32.0);
                n.display = Display::None;
            });
        commands.entity(actions_row).add_child(pause_btn);
    }

    let settings_btn = controls::button(
        commands,
        kit,
        Phrase::SettingsTitle.text(lang),
        Weight::Secondary,
        controls::Live::Yes,
        None,
        Press::Settings(SettingsPress::Fill(FillPress::Show)),
    );
    commands
        .entity(settings_btn)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.flex_grow = 1.0;
            n.flex_basis = px_fixed(0.0);
            n.min_height = m.px(32.0);
        });
    commands.entity(actions_row).add_child(settings_btn);

    actions_row
}

fn panel_label(commands: &mut Commands, kit: Kit, text: &str, ink: Color, bold: bool) -> Entity {
    let font = if bold {
        crate::hud::tf_bold(kit.fonts, kit.m.text)
    } else {
        crate::hud::tf(kit.fonts, kit.m.small)
    };
    commands
        .spawn((Text::new(text), font, TextColor(ink), Pickable::IGNORE))
        .id()
}

fn speed_chart(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let m = kit.m;
    let area = commands
        .spawn((
            Node {
                flex_grow: 2.0,
                flex_basis: px(0),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let label = panel_label(
        commands,
        kit,
        Phrase::CardFillSpeedChart.text(lang),
        tokens::MUTED,
        false,
    );
    let bars = commands
        .spawn((
            Node {
                height: m.px(80.0),
                padding: UiRect::all(m.px(5.0)),
                column_gap: px_fixed(2.0),
                align_items: AlignItems::End,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::TRACK_OFF.with_alpha(0.62)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    for level in [25.0, 50.0, 75.0] {
        let guide = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(level),
                    left: m.px(5.0),
                    right: m.px(5.0),
                    height: px(1),
                    ..default()
                },
                BackgroundColor(tokens::MUTED.with_alpha(0.16)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(bars).add_child(guide);
    }
    for index in 0..SAMPLES {
        let bar = commands
            .spawn((
                SpeedSample(index),
                Node {
                    flex_grow: 1.0,
                    height: Val::Percent(0.0),
                    min_height: px_fixed(1.0),
                    border_radius: BorderRadius::top(px_fixed(2.0)),
                    ..default()
                },
                BackgroundColor(tokens::ACCENT.with_alpha(if index + 1 == SAMPLES {
                    1.0
                } else {
                    0.25 + 0.60 * f32::from(u16::try_from(index).unwrap_or_default()) / 24.0
                })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(bars).add_child(bar);
    }
    let legend = speed_legend(commands, kit, lang);
    commands.entity(area).add_children(&[label, bars, legend]);
    area
}

fn speed_legend(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let m = kit.m;
    let legend = commands
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let start = panel_label(commands, kit, "−24 s", tokens::MUTED, false);
    let peak = popover_readout_text(
        commands,
        kit,
        Readout::PeakSpeed,
        tokens::ACCENT,
        m.small * 0.9,
        true,
    );
    let now = panel_label(
        commands,
        kit,
        Phrase::CardFillChartNow.text(lang),
        tokens::MUTED,
        false,
    );
    commands.entity(legend).add_children(&[start, peak, now]);
    legend
}

fn storage(commands: &mut Commands, kit: Kit) -> Entity {
    let m = kit.m;
    let area = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let caption =
        popover_readout_text(commands, kit, Readout::Cache, tokens::MUTED, m.small, false);
    let track = commands
        .spawn((
            Node {
                height: m.px(5.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::TRACK_OFF),
            Pickable::IGNORE,
        ))
        .id();
    let fill = commands
        .spawn((
            StorageMeter,
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(fill);
    commands.entity(area).add_children(&[caption, track]);
    area
}
