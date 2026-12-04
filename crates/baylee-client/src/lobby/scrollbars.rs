//! Native Bevy scrollbar gestures, with offsets retained across pane updates.
use super::{List, Metrics, Scrolled, scrolling::Scrollable};
use bevy::prelude::*;
use bevy::ui::{percent, px};
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};

/// Standard scrollbar track width on desktop vs touch/compact frames.
pub(crate) const fn bar_width(wide: bool) -> f32 {
    if wide { 12.0 } else { 8.0 }
}

/// Slim Ranked scrollbar track width on desktop vs touch/compact frames.
pub(crate) const fn slim_width(wide: bool) -> f32 {
    if wide { 6.0 } else { 5.0 }
}

/// Horizontal spacing on each side of a banded scrollbar track.
const BAND_GAP: f32 = 6.0;

/// Tighter gap beside a slim Ranked scrollbar track.
const SLIM_GAP: f32 = 4.0;

/// Total width reserved beside a scroller by [`band_stable`]: the gap before
/// the track, the track itself, and its trailing margin.
pub(crate) const fn band_gutter(wide: bool) -> f32 {
    BAND_GAP + bar_width(wide) + BAND_GAP
}

/// Total width reserved beside a scroller by [`band_slim_stable`].
pub(crate) const fn slim_gutter(wide: bool) -> f32 {
    SLIM_GAP + slim_width(wide) + SLIM_GAP
}

/// Puts `list` and a scrollbar for it side by side in `parent`; returns the
/// bar's track.
pub(crate) fn attach(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    metrics: Metrics,
) -> Entity {
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                column_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.flex_grow = 1.0;
        n.flex_basis = px(0);
        n.min_width = px(0);
    });
    let track = track(commands, list, metrics.frame == super::Frame::Compact);
    commands.entity(host).add_children(&[list, track]);
    commands.entity(parent).add_child(host);
    track
}

/// [`attach`] with a bar that shows only while `list` runs past its view and
/// keeps its gutter while hidden: an empty or short list draws no bar, and a
/// list that grows past its view never moves its rows sideways.
pub(crate) fn attach_stable(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    metrics: Metrics,
) -> Entity {
    let bar = attach(commands, parent, list, metrics);
    commands
        .entity(bar)
        .insert((OnlyWhenNeeded, StableGutter, Visibility::Hidden));
    bar
}

/// Puts `list` and an [`OnlyWhenNeeded`] scrollbar side by side in `parent`;
/// hidden (`Display::None`) while `list` fits so the content keeps 100% width.
pub(crate) fn attach_when_needed(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    wide: bool,
) -> Entity {
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                column_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.flex_grow = 1.0;
        n.flex_basis = px(0);
        n.min_width = px(0);
    });
    let bar = track(commands, list, wide);
    commands
        .entity(bar)
        .insert(OnlyWhenNeeded)
        .entry::<Node>()
        .and_modify(|mut node| node.display = Display::None);
    commands.entity(host).add_children(&[list, bar]);
    commands.entity(parent).add_child(host);
    bar
}

/// Puts `list` at full width in a flex-growing host under `parent` with an
/// [`OnlyWhenNeeded`] scrollbar overlaid at its right edge, returning
/// `(host, bar)` so callers can pin non-scrolling corner overlays inside `host`
/// directly below any header.
pub(crate) fn attach_overlay_host(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    wide: bool,
) -> (Entity, Entity) {
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.flex_grow = 1.0;
        n.flex_basis = px(0);
        n.min_width = px(0);
    });
    let bar = track(commands, list, wide);
    commands
        .entity(bar)
        .insert((OnlyWhenNeeded, ZIndex(2)))
        .entry::<Node>()
        .and_modify(|mut node| {
            node.position_type = PositionType::Absolute;
            node.right = px(4);
            node.top = px(4);
            node.bottom = px(4);
            node.height = Val::Auto;
            node.display = Display::None;
        });
    commands.entity(host).add_children(&[list, bar]);
    commands.entity(parent).add_child(host);
    (host, bar)
}

/// Slim Ranked scrollbar beside `list` in `parent` with a narrow right-aligned
/// gutter (`StableGutter`), keeping rows stable while hidden.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn attach_slim_stable(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    metrics: Metrics,
) -> Entity {
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                column_gap: px(SLIM_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.flex_grow = 1.0;
        n.flex_basis = px(0);
        n.min_width = px(0);
    });
    let bar = slim_track(commands, list, metrics.frame == super::Frame::Compact);
    commands
        .entity(bar)
        .insert((OnlyWhenNeeded, StableGutter, Visibility::Hidden));
    commands.entity(host).add_children(&[list, bar]);
    commands.entity(parent).add_child(host);
    bar
}

/// Like [`attach_slim_stable`], wrapping `list` in a clipping viewport entity
/// and returning `(viewport, bar)` so callers can overlay non-scrolling top and
/// bottom scroll-edge fade/chevron indicators directly over `list`.
pub(crate) fn attach_slim_stable_viewport(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    metrics: Metrics,
) -> (Entity, Entity) {
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                column_gap: px(SLIM_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let viewport = commands
        .spawn((
            Node {
                width: Val::Auto,
                height: percent(100),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                min_height: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).entry::<Node>().and_modify(|mut n| {
        n.width = percent(100);
        n.height = percent(100);
        n.flex_grow = 1.0;
        n.min_width = px(0);
        n.min_height = px(0);
    });
    let bar = slim_track(commands, list, metrics.frame == super::Frame::Compact);
    commands
        .entity(bar)
        .insert((OnlyWhenNeeded, StableGutter, Visibility::Hidden));
    commands.entity(viewport).add_child(list);
    commands.entity(host).add_children(&[viewport, bar]);
    commands.entity(parent).add_child(host);
    (viewport, bar)
}

/// Slim Ranked scrollbar beside `list` in `parent`, hidden (`Display::None`)
/// until `list` overflows.
pub(crate) fn attach_slim_when_needed(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    wide: bool,
) -> Entity {
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                column_gap: px(SLIM_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.flex_grow = 1.0;
        n.flex_basis = px(0);
        n.min_width = px(0);
    });
    let bar = slim_track(commands, list, wide);
    commands
        .entity(bar)
        .insert(OnlyWhenNeeded)
        .entry::<Node>()
        .and_modify(|mut node| node.display = Display::None);
    commands.entity(host).add_children(&[list, bar]);
    commands.entity(parent).add_child(host);
    bar
}

/// Slim stable-gutter band for compact Ranked views.
pub(crate) fn band_slim_stable(commands: &mut Commands, scroller: Entity, wide: bool) -> Entity {
    let w = slim_width(wide);
    let track = slim_track(commands, scroller, wide);
    commands.entity(track).insert((
        OnlyWhenNeeded,
        StableGutter,
        Visibility::Hidden,
        Node {
            width: px(w),
            height: percent(100),
            flex_shrink: 0.0,
            display: Display::Flex,
            margin: UiRect::right(px(SLIM_GAP)),
            border_radius: BorderRadius::all(px(w * 0.5)),
            ..default()
        },
    ));
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                flex_shrink: 1.0,
                min_height: px(0),
                overflow: Overflow::clip_y(),
                column_gap: px(SLIM_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(host).add_children(&[scroller, track]);
    commands.queue(move |world: &mut World| {
        if let Some(mut node) = world.get_mut::<Node>(scroller) {
            node.flex_grow = 1.0;
            node.flex_basis = px(0);
            node.min_width = px(0);
            node.max_height = percent(100);
        }
        if world.get::<BarWasUp>(scroller).is_some_and(|was| was.0)
            && let Some(mut shown) = world.get_mut::<Visibility>(track)
        {
            *shown = Visibility::Inherited;
        }
    });
    host
}

/// Wraps `scroller` and an [`OnlyWhenNeeded`] scrollbar in a horizontal band
/// and returns that band entity (used by sheets and dialogs).
pub(crate) fn band_when_needed(commands: &mut Commands, scroller: Entity, wide: bool) -> Entity {
    band(commands, scroller, wide, false)
}

/// A stable-width viewport: the hidden scrollbar keeps its gutter during
/// measurement and updates, so rebuilding content cannot move its controls.
pub(crate) fn band_stable(commands: &mut Commands, scroller: Entity, wide: bool) -> Entity {
    band(commands, scroller, wide, true)
}

#[derive(Component)]
pub(crate) struct StableGutter;

/// On a list a screen rebuilds: whether the [`OnlyWhenNeeded`] bar of the
/// list it replaces stood in the layout. If it did, the new bar of a
/// [`band_when_needed`] starts there too instead of a frame later, when
/// [`show_when_needed`] has seen the new list run over. Without it the
/// report sheet, rebuilt at every keystroke, stood its rows a gutter wider
/// for that one frame and then jumped back (feedback 01a23646). The bar of
/// a [`band_stable`] holds its gutter either way and starts shown, so it
/// does not go out and come back at every rebuild ([`remember_bars`] keeps
/// the answer for a [`Scrollable`] list).
#[derive(Component, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct BarWasUp(pub bool);

fn band(commands: &mut Commands, scroller: Entity, wide: bool, stable: bool) -> Entity {
    let w = bar_width(wide);
    let track = track(commands, scroller, wide);
    commands.entity(track).insert((
        OnlyWhenNeeded,
        Node {
            width: px(w),
            height: percent(100),
            flex_shrink: 0.0,
            display: if stable { Display::Flex } else { Display::None },
            margin: UiRect::right(px(BAND_GAP)),
            border_radius: BorderRadius::all(px(w * 0.5)),
            ..default()
        },
    ));
    if stable {
        commands
            .entity(track)
            .insert((StableGutter, Visibility::Hidden));
    }
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                flex_shrink: 1.0,
                min_height: px(0),
                overflow: Overflow::clip_y(),
                column_gap: px(BAND_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(host).add_children(&[scroller, track]);
    commands.queue(move |world: &mut World| {
        let mut transferred_max_height = Val::Auto;
        if let Some(mut node) = world.get_mut::<Node>(scroller) {
            if node.max_height != Val::Auto && node.max_height != percent(100) {
                transferred_max_height = node.max_height;
            }
            node.flex_grow = 1.0;
            node.flex_basis = px(0);
            node.min_width = px(0);
            node.max_height = percent(100);
        }
        if transferred_max_height != Val::Auto
            && let Some(mut host_node) = world.get_mut::<Node>(host)
        {
            host_node.max_height = transferred_max_height;
        }
        if !world.get::<BarWasUp>(scroller).is_some_and(|was| was.0) {
            return;
        }
        if stable {
            if let Some(mut shown) = world.get_mut::<Visibility>(track) {
                *shown = Visibility::Inherited;
            }
        } else if let Some(mut bar) = world.get_mut::<Node>(track) {
            bar.display = Display::Flex;
        }
    });
    host
}

/// The bar itself for `list`, a track with its thumb, wider for a finger
/// (`wide`); the caller stands it beside the list.
pub(crate) fn track(commands: &mut Commands, list: Entity, wide: bool) -> Entity {
    let w = bar_width(wide);
    let radius = w * 0.5;
    let track = commands
        .spawn((
            Node {
                width: px(w),
                height: percent(100),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(radius)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.12, 0.18, 0.72)),
            Scrollbar::new(list, ControlOrientation::Vertical, 44.0),
        ))
        .id();
    let thumb = commands
        .spawn((
            ScrollbarThumb {
                border_radius: BorderRadius::all(px(radius)),
                border: UiRect::all(px(1)),
            },
            Node {
                width: percent(100),
                border_radius: BorderRadius::all(px(radius)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.42, 0.49, 0.60)),
            BorderColor::all(Color::srgb(0.56, 0.64, 0.75)),
            UiTransform::default(),
            crate::ambience::Feel::tinting_to(
                Color::srgb(0.42, 0.49, 0.60),
                Color::srgb(0.58, 0.68, 0.82),
            ),
            Pickable::default(),
        ))
        .id();
    commands.entity(track).add_child(thumb);
    track
}

fn slim_track(commands: &mut Commands, list: Entity, wide: bool) -> Entity {
    let w = slim_width(wide);
    let radius = w * 0.5;
    let track = commands
        .spawn((
            Node {
                width: px(w),
                height: percent(100),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(radius)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.12, 0.18, 0.48)),
            Scrollbar::new(list, ControlOrientation::Vertical, 44.0),
        ))
        .id();
    let thumb = commands
        .spawn((
            ScrollbarThumb {
                border_radius: BorderRadius::all(px(radius)),
                border: UiRect::ZERO,
            },
            Node {
                width: percent(100),
                border_radius: BorderRadius::all(px(radius)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.46, 0.54, 0.66)),
            UiTransform::default(),
            crate::ambience::Feel::tinting_to(
                Color::srgb(0.46, 0.54, 0.66),
                Color::srgb(0.64, 0.74, 0.88),
            ),
            Pickable::default(),
        ))
        .id();
    commands.entity(track).add_child(thumb);
    track
}

/// A scrollbar shown only while its list is taller than its view: the front
/// door's page (owner, 09.10.2026: a form taller than the window scrolls,
/// with a bar that says so), which most windows hold whole.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct OnlyWhenNeeded;

/// Shows an [`OnlyWhenNeeded`] bar while its list runs past its view, and
/// hides it otherwise; written only when that changes.
///
/// Taken out of the layout while hidden (`Display::None`), so a page that
/// fits keeps its whole width and stays centred.
pub(crate) fn show_when_needed(
    mut bars: Query<
        (&Scrollbar, &mut Node, &mut Visibility, Has<StableGutter>),
        With<OnlyWhenNeeded>,
    >,
    lists: Query<&ComputedNode>,
) {
    for (bar, mut node, mut visibility, stable) in &mut bars {
        let Ok(list) = lists.get(bar.target) else {
            continue;
        };
        let inv = list.inverse_scale_factor();
        let slack = if inv > 0.0 { 2.0 / inv } else { 2.0 };
        let runs_over = list.size.y > 0.0 && list.content_size.y > list.size.y + slack;
        let display = if runs_over || stable {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        if stable {
            let next = if runs_over {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *visibility != next {
                *visibility = next;
            }
        }
    }
}

/// Notes for each remembered list whether its bar stands, so the list a
/// rebuild puts in its place can start its own the same way ([`BarWasUp`]).
/// Written only when that changes.
#[allow(clippy::type_complexity)] // one bar and the two things that hide it
pub(super) fn remember_bars(
    bars: Query<
        (&Scrollbar, &Node, &Visibility),
        (
            With<OnlyWhenNeeded>,
            Or<(Changed<Node>, Changed<Visibility>)>,
        ),
    >,
    lists: Query<&Scrollable>,
    mut memory: ResMut<Scrolled>,
) {
    for (bar, node, shown) in &bars {
        let Ok(which) = lists.get(bar.target) else {
            continue;
        };
        let up = node.display != Display::None && *shown != Visibility::Hidden;
        if memory.bar(which.0) != up {
            memory.set_bar(which.0, up);
        }
    }
}

pub(super) fn remember(
    rows: Query<(&ScrollPosition, &Scrollable), Changed<ScrollPosition>>,
    mut memory: ResMut<Scrolled>,
) {
    for (position, which) in &rows {
        if !matches!(which.0, List::PickerSets)
            && (memory.get(which.0) - position.y).abs() > f32::EPSILON
        {
            memory.set(which.0, position.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn show_when_needed_ignores_hidpi_rounding_overhang_and_keeps_stable_gutter() {
        let mut app = App::new();
        app.add_systems(Update, show_when_needed);

        let list = app
            .world_mut()
            .spawn(ComputedNode {
                // 2x Retina scale: 430.5 logical px = 861 physical px; 1 logical px
                // rounding overhang = 2 physical px.
                size: Vec2::new(800.0, 861.0),
                content_size: Vec2::new(800.0, 863.0),
                inverse_scale_factor: 0.5,
                ..default()
            })
            .id();
        let collapsible = app
            .world_mut()
            .spawn((
                OnlyWhenNeeded,
                Node {
                    display: Display::None,
                    ..default()
                },
                Visibility::Inherited,
                Scrollbar::new(list, ControlOrientation::Vertical, 44.0),
            ))
            .id();
        let stable = app
            .world_mut()
            .spawn((
                OnlyWhenNeeded,
                StableGutter,
                Node {
                    display: Display::Flex,
                    ..default()
                },
                Visibility::Hidden,
                Scrollbar::new(list, ControlOrientation::Vertical, 44.0),
            ))
            .id();

        app.update();
        assert_eq!(
            app.world().get::<Node>(collapsible).unwrap().display,
            Display::None,
            "1 logical px rounding overhang on 2x display does not show scrollbar"
        );
        assert_eq!(
            app.world().get::<Node>(stable).unwrap().display,
            Display::Flex,
            "stable gutter stays in layout while hidden"
        );
        assert_eq!(
            *app.world().get::<Visibility>(stable).unwrap(),
            Visibility::Hidden
        );

        // Real overflow (30 logical px = 60 physical px) reveals both bars.
        app.world_mut()
            .get_mut::<ComputedNode>(list)
            .unwrap()
            .content_size
            .y = 921.0;
        app.update();
        assert_eq!(
            app.world().get::<Node>(collapsible).unwrap().display,
            Display::Flex
        );
        assert_eq!(
            app.world().get::<Node>(stable).unwrap().display,
            Display::Flex
        );
        assert_eq!(
            *app.world().get::<Visibility>(stable).unwrap(),
            Visibility::Inherited
        );
    }

    #[test]
    fn slim_ranked_scrollbars_are_narrower_than_standard_bars() {
        assert!(slim_width(false) < bar_width(false));
        assert!(slim_width(true) < bar_width(true));
        let mut app = App::new();
        let parent = app.world_mut().spawn(Node::default()).id();
        let list = app.world_mut().spawn(Node::default()).id();
        let metrics = Metrics::of(1440.0);
        let mut commands = app.world_mut().commands();
        let bar = attach_slim_stable(&mut commands, parent, list, metrics);
        app.world_mut().flush();
        assert_eq!(
            app.world().get::<Node>(bar).unwrap().width,
            px(slim_width(false))
        );
        assert!(app.world().get::<StableGutter>(bar).is_some());
    }

    /// A list rebuilt while it runs over keeps its bar from the new tree's
    /// first frame when the old bar stood (`BarWasUp`): its rows stand as
    /// wide on that frame as on every later one. Without the mark the first
    /// frame laid them out a gutter wider (the report sheet at every
    /// keystroke, feedback 01a23646).
    #[test]
    fn a_rebuilt_list_that_ran_over_keeps_its_bar_from_the_first_frame() {
        fn first_and_settled(was_up: bool) -> (f32, f32) {
            let (mut app, _) = crate::face::tests::layout_app();
            app.add_systems(
                PostUpdate,
                show_when_needed.after(bevy::ui::UiSystems::Layout),
            );
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px(400),
                    height: px(300),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            let rows = commands
                .spawn(Node {
                    width: percent(100),
                    height: px(1000),
                    flex_shrink: 0.0,
                    ..default()
                })
                .id();
            let list = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    BarWasUp(was_up),
                ))
                .add_child(rows)
                .id();
            let host = band_when_needed(&mut commands, list, false);
            commands.entity(root).add_child(host);
            app.world_mut().flush();
            let width = |app: &App| app.world().get::<ComputedNode>(rows).unwrap().size.x;
            app.update();
            let first = width(&app);
            for _ in 0..3 {
                app.update();
            }
            (first, width(&app))
        }
        let (first, settled) = first_and_settled(true);
        assert!(settled < 399.0, "the bar takes its gutter: {settled}");
        assert!(
            (first - settled).abs() < 0.5,
            "the first frame stands as wide as the settled ones: {first} against {settled}"
        );
        let (first, settled) = first_and_settled(false);
        assert!(
            first > settled + 1.0,
            "unmarked, the first frame is a gutter wider: {first} against {settled}"
        );
    }

    /// A page a screen rebuilds at every press keeps its bar through the
    /// rebuild: the list's memory says whether the bar stood
    /// (`remember_bars`), and the stable band of the new tree starts it
    /// shown. Started hidden, the Daily page's bar went out at every press
    /// and came back a frame later (owner, 04.12.2026: the page flickers).
    #[test]
    fn a_remembered_list_keeps_its_bar_shown_through_a_rebuild() {
        fn page(app: &mut App, rows_tall: f32) -> (Entity, Entity) {
            let was_up = app.world().resource::<Scrolled>().bar(List::Table);
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px(400),
                    height: px(300),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            let rows = commands
                .spawn(Node {
                    width: percent(100),
                    height: px(rows_tall),
                    flex_shrink: 0.0,
                    ..default()
                })
                .id();
            let list = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    Scrollable(List::Table),
                    BarWasUp(was_up),
                ))
                .add_child(rows)
                .id();
            let host = band_stable(&mut commands, list, false);
            commands.entity(root).add_child(host);
            app.world_mut().flush();
            let bar = app
                .world_mut()
                .query_filtered::<(Entity, &Scrollbar), With<OnlyWhenNeeded>>()
                .iter(app.world())
                .find(|(_, bar)| bar.target == list)
                .map(|(entity, _)| entity)
                .expect("the band's bar");
            (root, bar)
        }
        let shown = |app: &App, bar: Entity| *app.world().get::<Visibility>(bar).unwrap();

        let (mut app, _) = crate::face::tests::layout_app();
        app.init_resource::<Scrolled>().add_systems(
            PostUpdate,
            (show_when_needed, remember_bars)
                .chain()
                .after(bevy::ui::UiSystems::Layout),
        );
        let (root, bar) = page(&mut app, 1000.0);
        assert_eq!(shown(&app, bar), Visibility::Hidden, "nothing is known yet");
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(shown(&app, bar), Visibility::Inherited);
        assert!(app.world().resource::<Scrolled>().bar(List::Table));
        assert!(
            !app.world().resource::<Scrolled>().bar(List::Standings),
            "each list has its own answer"
        );

        // The press: the same page, drawn again.
        app.world_mut().entity_mut(root).despawn();
        let (root, bar) = page(&mut app, 1000.0);
        assert_eq!(
            shown(&app, bar),
            Visibility::Inherited,
            "the new bar stands before layout has measured the new list"
        );
        app.update();
        assert_eq!(shown(&app, bar), Visibility::Inherited);

        // A page that fits puts the bar out, keeps its room, and says so
        // to the next one.
        app.world_mut().entity_mut(root).despawn();
        let (_, bar) = page(&mut app, 100.0);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(shown(&app, bar), Visibility::Hidden);
        assert_eq!(
            app.world().get::<Node>(bar).unwrap().display,
            Display::Flex,
            "the gutter stays"
        );
        assert!(!app.world().resource::<Scrolled>().bar(List::Table));
        let (_, bar) = page(&mut app, 100.0);
        assert_eq!(shown(&app, bar), Visibility::Hidden);
    }
}
