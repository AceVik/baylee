//! Native Bevy scrollbars beside or over a list: the tracks, their gutters,
//! and the bar that stands only while its list runs over.
//!
//! The lobby's lists attach theirs at the lobby's own sizes and remember where
//! each was left (`lobby::scrollbars`, which re-exports this); the shell's
//! sheets band theirs from here.

use bevy::prelude::*;
use bevy::ui::{percent, px};
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};

/// Standard scrollbar track width on desktop vs touch/compact frames.
pub const fn bar_width(wide: bool) -> f32 {
    if wide { 12.0 } else { 8.0 }
}

/// Slim Ranked scrollbar track width on desktop vs touch/compact frames.
pub const fn slim_width(wide: bool) -> f32 {
    if wide { 6.0 } else { 5.0 }
}

/// Horizontal spacing on each side of a banded scrollbar track.
pub const BAND_GAP: f32 = 6.0;

/// Tighter gap beside a slim Ranked scrollbar track.
pub const SLIM_GAP: f32 = 4.0;

/// Total width reserved beside a scroller by [`band_stable`]: the gap before
/// the track, the track itself, and its trailing margin.
pub const fn band_gutter(wide: bool) -> f32 {
    BAND_GAP + bar_width(wide) + BAND_GAP
}

/// Total width reserved beside a scroller by [`band_slim_stable`].
pub const fn slim_gutter(wide: bool) -> f32 {
    SLIM_GAP + slim_width(wide) + SLIM_GAP
}

/// Puts `list` and an [`OnlyWhenNeeded`] scrollbar side by side in `parent`;
/// hidden (`Display::None`) while `list` fits so the content keeps 100% width.
pub fn attach_when_needed(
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
pub fn attach_overlay_host(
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

/// Slim Ranked scrollbar beside `list` in `parent`, hidden (`Display::None`)
/// until `list` overflows.
pub fn attach_slim_when_needed(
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
pub fn band_slim_stable(commands: &mut Commands, scroller: Entity, wide: bool) -> Entity {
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

/// Wraps `scroller` in a band whose [`OnlyWhenNeeded`] bar lies over the
/// band's right edge, centred in the `pad` its content keeps there, and
/// returns that band (a sheet's body).
///
/// The bar takes no room in the layout, so the content is as wide with it
/// as without it: a list that starts or stops running over, and a screen
/// rebuilt around it, never move a control sideways. A banded bar that
/// leaves the layout while hidden did: every rebuild of the Create table
/// sheet started its bar hidden, stood the form a gutter wider for that one
/// frame and jumped back on the next (owner, 04.12.2026). It is shown and
/// hidden by its visibility alone ([`StableGutter`]), which
/// [`show_when_needed`] settles after layout in the frame that draws it.
pub fn band_overlaid(commands: &mut Commands, scroller: Entity, wide: bool, pad: f32) -> Entity {
    // Never wider than the padding it lies in, less a hair on each side.
    let w = bar_width(wide).min((pad - 4.0).max(4.0));
    let inset = ((pad - w) * 0.5).max(0.0);
    let track = track(commands, scroller, wide);
    commands.entity(track).insert((
        OnlyWhenNeeded,
        StableGutter,
        Visibility::Hidden,
        ZIndex(2),
        Node {
            position_type: PositionType::Absolute,
            right: px(inset),
            top: px(BAND_GAP),
            bottom: px(BAND_GAP),
            width: px(w),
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
pub fn band_when_needed(commands: &mut Commands, scroller: Entity, wide: bool) -> Entity {
    band(commands, scroller, wide, false)
}

/// A stable-width viewport: the hidden scrollbar keeps its gutter during
/// measurement and updates, so rebuilding content cannot move its controls.
pub fn band_stable(commands: &mut Commands, scroller: Entity, wide: bool) -> Entity {
    band(commands, scroller, wide, true)
}

/// A bar that keeps its gutter while hidden, so the rows beside it never move
/// sideways when the list starts or stops running over.
#[derive(Component)]
pub struct StableGutter;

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
pub struct BarWasUp(pub bool);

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
pub fn track(commands: &mut Commands, list: Entity, wide: bool) -> Entity {
    let [ground, thumb_face, rim, hot] = crate::look::TAVERN.bar;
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
            BackgroundColor(ground),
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
            BackgroundColor(thumb_face),
            BorderColor::all(rim),
            UiTransform::default(),
            crate::feel::Feel::tinting_to(thumb_face, hot),
            Pickable::default(),
        ))
        .id();
    commands.entity(track).add_child(thumb);
    track
}

/// Colours the bars at and below `root` for a page that keeps another hour than
/// the shell's: the front door and the advent calendar.
pub fn keep_hour(commands: &mut Commands, root: Entity, hour: crate::look::Hour) {
    if hour == crate::look::Hour::Tavern {
        return;
    }
    let [ground, face, rim, hot] = hour.look().bar;
    commands.queue(move |world: &mut World| {
        let mut left = vec![root];
        while let Some(at) = left.pop() {
            if let Some(children) = world.get::<Children>(at) {
                left.extend(children.iter());
            }
            let Ok(mut node) = world.get_entity_mut(at) else {
                continue;
            };
            if node.contains::<Scrollbar>() {
                node.insert(BackgroundColor(ground));
            } else if node.contains::<ScrollbarThumb>() {
                node.insert((
                    BackgroundColor(face),
                    BorderColor::all(rim),
                    crate::feel::Feel::tinting_to(face, hot),
                ));
            }
        }
    });
}

/// A slim track for `list` (the Ranked views'), [`slim_width`] wide.
pub fn slim_track(commands: &mut Commands, list: Entity, wide: bool) -> Entity {
    let [ground, _, thumb_face, hot] = crate::look::TAVERN.bar;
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
            BackgroundColor(ground.with_alpha(0.48)),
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
            BackgroundColor(thumb_face),
            UiTransform::default(),
            crate::feel::Feel::tinting_to(thumb_face, hot),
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
pub struct OnlyWhenNeeded;

/// Shows an [`OnlyWhenNeeded`] bar while its list runs past its view, and
/// hides it otherwise; written only when that changes.
///
/// Taken out of the layout while hidden (`Display::None`), so a page that
/// fits keeps its whole width and stays centred.
pub fn show_when_needed(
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

    /// A bar is brass in the shell, and a page that keeps the blue hour
    /// colours its own, wherever it stands below the page.
    #[test]
    fn a_page_at_dusk_colours_its_own_bars() {
        use crate::look::{DUSK, Hour, TAVERN};
        for (hour, look) in [(Hour::Tavern, &TAVERN), (Hour::Dusk, &DUSK)] {
            let mut world = World::new();
            let mut commands = world.commands();
            let list = commands.spawn(Node::default()).id();
            let bar = track(&mut commands, list, false);
            let page = commands.spawn(Node::default()).add_child(bar).id();
            keep_hour(&mut commands, page, hour);
            world.flush();
            let face = |world: &World, at| world.get::<BackgroundColor>(at).map(|c| c.0);
            assert_eq!(face(&world, bar), Some(look.bar[0]));
            let thumb = world.get::<Children>(bar).expect("a thumb")[0];
            assert_eq!(face(&world, thumb), Some(look.bar[1]));
        }
    }
}
