//! The lobby's scrollbars: attached at the lobby's own sizes, and remembered
//! per list across the rebuilds of its panes. The tracks, the bands and the
//! bar that stands only while its list runs over are the kit's
//! (`baylee_client_kit::scrollbars`), re-exported here.
pub(crate) use baylee_client_kit::scrollbars::*;

use super::{List, Metrics, Scrolled, scrolling::Scrollable};
use bevy::prelude::*;
use bevy::ui::{percent, px};
use bevy::ui_widgets::Scrollbar;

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

/// Slim Ranked scrollbar beside `list` in `parent` with a narrow right-aligned
/// gutter (`StableGutter`), keeping rows stable while hidden.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn attach_slim_stable(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    metrics: Metrics,
) -> Entity {
    slim_stable(commands, parent, list, metrics, 1.0, px(0))
}

/// Like [`attach_slim_stable`], as high as what is in `list` until its parent
/// runs out of room, and scrolling from there on.
pub(crate) fn attach_slim_stable_fitting(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    metrics: Metrics,
) -> Entity {
    slim_stable(commands, parent, list, metrics, 0.0, Val::Auto)
}

fn slim_stable(
    commands: &mut Commands,
    parent: Entity,
    list: Entity,
    metrics: Metrics,
    flex_grow: f32,
    flex_basis: Val,
) -> Entity {
    let host = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow,
                flex_basis,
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
#[cfg(not(target_arch = "wasm32"))]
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
            let (mut app, _) = crate::face::testing::layout_app();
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

        let (mut app, _) = crate::face::testing::layout_app();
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
