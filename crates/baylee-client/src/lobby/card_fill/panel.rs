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
    } else if !hover_allowed
        || now >= panel.hover_until
        || !matches!(panel.drawn, Some((_, _, _, false)))
    {
        // The grace period bridges a rebuilt trigger under the pointer. A
        // short sweep across the icon must never open the panel after exit.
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
    fresh: Query<(), Added<StorageMeter>>,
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
    let buttons = FillButtons::for_progress(progress);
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
            // These values start empty. A character break gives the flex
            // pass a one-glyph minimum and can turn the status into a
            // vertical stack on the next reading. Only prose may wrap.
            if matches!(
                readout,
                Readout::Status | Readout::RoundShort | Readout::Cache
            ) {
                TextLayout::new(Justify::Left, LineBreak::WordBoundary)
            } else {
                TextLayout::no_wrap()
            },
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

/// One group of readings in the retained sheet. Keep labels and values in
/// separate nodes so a varying speed never moves the neighbouring tile.
fn column(commands: &mut Commands, kit: Kit, gap: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(gap),
                flex_shrink: 0.0,
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

fn row(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(8.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

fn caption(commands: &mut Commands, kit: Kit, label: Phrase) -> Entity {
    commands
        .spawn((
            Text::new(label.text(kit.language)),
            TextLayout::new(Justify::Left, LineBreak::WordBoundary),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            Node {
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Text to the left of a fixed-width number takes the remainder of a row.
/// A column caption instead keeps its intrinsic height.
fn row_caption(commands: &mut Commands, kit: Kit, label: Phrase) -> Entity {
    let name = caption(commands, kit, label);
    commands
        .entity(name)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_basis = px(0);
            node.flex_grow = 1.;
            node.flex_shrink = 1.;
        });
    name
}

fn metric(commands: &mut Commands, kit: Kit, label: Phrase, value: Readout) -> Entity {
    let line = row(commands, kit);
    let name = row_caption(commands, kit, label);
    let value = popover_readout_text(commands, kit, value, tokens::INK, kit.m.small, true);
    commands
        .entity(value)
        .insert(TextLayout::new(Justify::Right, LineBreak::NoWrap))
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    commands.entity(line).add_children(&[name, value]);
    line
}

/// Both views start with the actual disk share. A stop or a pause is shown
/// here, next to the percentage, even if the steady-state readings are hidden.
fn headline(commands: &mut Commands, kit: Kit) -> Entity {
    let m = kit.m;
    let line = row(commands, kit);
    let heading = column(commands, kit, 2.);
    commands
        .entity(heading)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.width = percent(74);
            n.flex_grow = 1.;
            n.flex_shrink = 1.;
        });
    let title = commands
        .spawn((
            Text::new(Phrase::CardFillPanelTitle.text(kit.language)),
            crate::hud::tf_bold(kit.fonts, m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let status = popover_readout_text(
        commands,
        kit,
        Readout::Status,
        tokens::ACCENT,
        m.small,
        true,
    );
    commands.entity(heading).add_children(&[title, status]);
    let percent = popover_readout_text(
        commands,
        kit,
        Readout::Percent,
        tokens::ACCENT,
        m.head,
        true,
    );
    commands
        .entity(percent)
        .insert(TextLayout::no_wrap())
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    commands.entity(line).add_children(&[heading, percent]);
    line
}

fn track(
    commands: &mut Commands,
    kit: Kit,
    color: Color,
    height: f32,
    marker: impl Component,
) -> Entity {
    let fill = commands
        .spawn((
            marker,
            Node {
                width: percent(0),
                height: percent(100),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(color),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                height: kit.m.px(height),
                flex_shrink: 0.,
                border_radius: BorderRadius::MAX,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::TRACK_OFF),
            Pickable::IGNORE,
        ))
        .add_child(fill)
        .id()
}

fn rates(commands: &mut Commands, kit: Kit) -> Entity {
    let holder = row(commands, kit);
    commands
        .entity(holder)
        .insert(BackgroundColor(tokens::ACCENT.with_alpha(0.06)))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.padding = UiRect::axes(kit.m.px(10.), kit.m.px(7.));
            n.align_items = AlignItems::Start;
            n.border_radius = BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL));
        });
    for (name, value) in [
        (Phrase::CardFillTileSpeed, Readout::Speed),
        (Phrase::CardFillTileRemaining, Readout::RemainingTime),
        (Phrase::CardFillQueued, Readout::Queued),
    ] {
        let block = column(commands, kit, 2.);
        commands.entity(block).entry::<Node>().and_modify(|mut n| {
            n.width = percent(30);
            n.flex_grow = 1.;
        });
        let name = caption(commands, kit, name);
        let value = popover_readout_text(commands, kit, value, tokens::INK, kit.m.text, true);
        commands.entity(block).add_children(&[value, name]);
        commands.entity(holder).add_child(block);
    }
    holder
}

/// On hover keep the readings compact and non-interactive. A click pins a
/// larger panel, with work in progress, session totals and recovery actions.
pub(in crate::lobby) fn popover(
    commands: &mut Commands,
    lang: Lang,
    kit: Kit,
    interactive: bool,
) -> Entity {
    let phone = kit.m.frame == crate::shellkit::Frame::Phone;
    let root = column(commands, kit, if phone { 4. } else { 9. });
    let head = headline(commands, kit);
    let progress = track(commands, kit, tokens::ACCENT, 6., FillBar);
    let count = metric(commands, kit, Phrase::CardFillTileCards, Readout::CountPair);
    let round = popover_readout_text(
        commands,
        kit,
        Readout::RoundShort,
        tokens::MUTED,
        kit.m.small,
        false,
    );
    let detail = column(commands, kit, 3.);
    commands.entity(detail).add_children(&[count, round]);
    let live = rates(commands, kit);
    commands
        .entity(root)
        .add_children(&[head, progress, detail, live]);
    if !phone {
        let chart = speed_chart(commands, kit);
        commands.entity(root).add_child(chart);
    }
    if interactive && !phone {
        let totals = session(commands, kit);
        commands.entity(root).add_child(totals);
    }
    let storage = column(commands, kit, 4.);
    let missing = metric(commands, kit, Phrase::CardFillTileMissing, Readout::Missing);
    let cache = popover_readout_text(
        commands,
        kit,
        Readout::Cache,
        tokens::MUTED,
        kit.m.small,
        false,
    );
    let used = track(commands, kit, tokens::GOLD, 3., StorageMeter);
    commands
        .entity(storage)
        .add_children(&[missing, cache, used]);
    if interactive {
        let free = metric(commands, kit, Phrase::CardFillDiskFree, Readout::DiskFree);
        commands.entity(storage).add_child(free);
    }
    commands.entity(root).add_child(storage);
    if interactive {
        // A short window or larger text can make a pinned panel taller
        // than the viewport. Keep the controls outside the scrolling list.
        commands
            .entity(root)
            .insert((
                baylee_client_kit::scroll::WheelScrolls,
                ScrollPosition::default(),
                Pickable::default(),
            ))
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.max_height = Val::Vh(if phone { 55. } else { 65. });
                n.overflow = Overflow::scroll_y();
            });
        let frame = column(commands, kit, 5.);
        let actions = actions(commands, kit, lang);
        commands.entity(frame).add_children(&[root, actions]);
        frame
    } else {
        let hint = caption(commands, kit, Phrase::CardFillPanelActions);
        commands.entity(root).add_child(hint);
        root
    }
}

fn session(commands: &mut Commands, kit: Kit) -> Entity {
    let block = column(commands, kit, 4.);
    let title = commands
        .spawn((
            Text::new(Phrase::CardFillRun.text(kit.language)),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(block).add_child(title);
    for (name, readout) in [
        (Phrase::CardFillTileDownloaded, Readout::DownloadedSize),
        (Phrase::CardFillTileActive, Readout::ActiveTime),
        (Phrase::CardFillInFlight, Readout::InFlight),
    ] {
        let line = metric(commands, kit, name, readout);
        commands.entity(block).add_child(line);
    }
    block
}

fn actions(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let actions = row(commands, kit);
    commands
        .entity(actions)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_wrap = FlexWrap::Wrap;
            node.justify_content = JustifyContent::End;
        });
    let states = [
        FillButtons::Going,
        FillButtons::Paused,
        FillButtons::Stopped,
    ]
    .into_iter()
    .chain(Budget::ALL.into_iter().skip(1).map(FillButtons::Raise));
    for state in states {
        let Some((label, action)) = state.action(lang) else {
            continue;
        };
        let button = controls::button_compact(
            commands,
            kit,
            None,
            &label,
            Weight::Primary,
            controls::Live::Yes,
            Press::Settings(SettingsPress::Fill(action)),
        );
        commands
            .entity(button)
            .insert(Action(state))
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
        commands.entity(actions).add_child(button);
    }
    let settings = controls::button_compact(
        commands,
        kit,
        Some(crate::hud::glyph::GEAR),
        Phrase::SettingsTitle.text(lang),
        Weight::Secondary,
        controls::Live::Yes,
        Press::Settings(SettingsPress::Fill(FillPress::Show)),
    );
    commands.entity(actions).add_child(settings);
    actions
}

/// Twenty-four samples share one scale. Every column has a fixed horizontal
/// allocation so changes in speed affect only its height.
fn speed_chart(commands: &mut Commands, kit: Kit) -> Entity {
    let area = column(commands, kit, 4.);
    let legend = row(commands, kit);
    let title = row_caption(commands, kit, Phrase::CardFillSpeedChart);
    let peak = popover_readout_text(
        commands,
        kit,
        Readout::PeakSpeed,
        tokens::ACCENT,
        kit.m.small,
        true,
    );
    commands
        .entity(peak)
        .insert(TextLayout::no_wrap())
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    commands.entity(legend).add_children(&[title, peak]);
    let bars = commands
        .spawn((
            Node {
                height: kit.m.px(40.),
                column_gap: kit.m.px(3.),
                align_items: AlignItems::End,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for index in 0..SAMPLES {
        let bar = commands
            .spawn((
                SpeedSample(index),
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    height: percent(0),
                    min_height: px_fixed(1.0),
                    border_radius: BorderRadius::top(kit.m.px(3.)),
                    ..default()
                },
                BackgroundColor(tokens::ACCENT.with_alpha(if index + 1 == SAMPLES {
                    1.
                } else {
                    0.25 + 0.6 * f32::from(u16::try_from(index).unwrap_or_default()) / 24.
                })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(bars).add_child(bar);
    }
    commands.entity(area).add_children(&[legend, bars]);
    area
}

#[cfg(all(
    test,
    not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))
))]
mod tests {
    use super::*;
    use crate::shellkit::{
        TextSize, Viewport,
        header::testing::{bounds, layout_app},
    };

    #[test]
    fn hover_keeps_long_readings_inside_the_card_at_larger_text_steps() {
        for (lang, step) in [(Lang::En, TextSize::M), (Lang::De, TextSize::Xl)] {
            let (mut app, fonts) = layout_app();
            let mut state = LobbyState::new();
            state.lobby.set_lang(lang);
            let board = FillBoard {
                progress: Progress {
                    status: Status::Stopped(Stop::CannotWrite),
                    pictures_done: 46_231,
                    pictures_total: 62_305,
                    round: Some(baylee_client_core::cachefill::Round::Large),
                    rounds: 2,
                    cached: Some(2_349_000_000),
                    budget: Budget::Five.bytes(),
                    ..default()
                },
                speeds: [10_000_000; SAMPLES],
                ..default()
            };
            app.insert_resource(state)
                .insert_resource(board)
                .add_systems(Update, (show, update_panel));
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(Viewport::desktop(1280., 720.), step),
                language: lang,
            };
            let panel = {
                let mut commands = app.world_mut().commands();
                let body = popover(&mut commands, lang, kit, false);
                commands
                    .spawn(Node {
                        width: kit.m.px(404.),
                        padding: UiRect::all(kit.m.px(14.)),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .add_child(body)
                    .id()
            };
            app.world_mut().flush();
            app.update();
            app.update();
            let outer = bounds(app.world(), panel);
            let mut values = app.world_mut().query::<(Entity, &Text)>();
            for (entity, value) in values.iter(app.world()) {
                let inner = bounds(app.world(), entity);
                assert!(
                    outer.contains(inner.center())
                        && inner.min.x >= outer.min.x
                        && inner.max.x <= outer.max.x
                        && inner.height() <= kit.m.small * 6.,
                    "{lang:?} {}: {inner:?} outside {outer:?}",
                    value.0
                );
            }
            assert!(
                outer.height() > 0. && outer.height() + kit.m.header + 12. < 720.,
                "{outer:?}"
            );
        }
    }
}
