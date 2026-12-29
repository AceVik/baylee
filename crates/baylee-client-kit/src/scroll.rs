//! Turning a wheel or a swipe into scrolling, on whatever list is under the
//! pointer.
//!
//! `Overflow::scroll_y` only *clips*: Bevy moves the content when
//! [`ScrollPosition`] changes and nothing changes it on its own. A list that
//! should answer the wheel carries [`WheelScrolls`]; [`scroll_lists`] moves the
//! nearest one at or above what the pointer is on, passing a gesture an
//! exhausted inner list cannot take up to the next one, and says so with a
//! [`ListScrolled`] message for whoever remembers where a list was left (the
//! lobby). It was the lobby's `scrolls`; the shell's sheets and the table's
//! zone browser scroll the same way.

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::{PointerDrag, PointerScroll};
use bevy::prelude::*;

/// What one line of wheel travel moves a list, in logical pixels.
pub const WHEEL_LINE: f32 = 32.0;

/// A list the wheel and a swipe scroll.
#[derive(Component, Clone, Copy, Default, Debug)]
pub struct WheelScrolls;

/// A list that answers the wheel itself, wherever the pointer is (the report
/// desk's): [`scroll_lists`] moves it under a finger only.
#[derive(Component, Clone, Copy, Default, Debug)]
pub struct ScrollsItself;

/// While set, a wheel or a swipe scrolls nothing and is dropped: the client
/// holds it while the screen is moving under the pointer (an arrival, the
/// lobby's entrance), and keeps it equal to that each frame.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ScrollPaused(pub bool);

/// A list a gesture moved, and where to.
#[derive(Message, Clone, Copy, PartialEq, Debug)]
pub struct ListScrolled {
    /// The list.
    pub list: Entity,
    /// Its new offset, in logical pixels.
    pub y: f32,
}

/// Where a list ends up after a gesture.
///
/// Bevy clamps what it *draws* but leaves [`ScrollPosition`] alone, so an
/// offset past the end would have to be unwound before the list moved again —
/// a swipe that ran off the bottom would then need the same distance back
/// before anything happened. The two sizes are physical pixels and the offset
/// is logical, which is what `scale` (a `ComputedNode`'s inverse scale factor)
/// converts between. The table's own scrolling (`hud::scroll`) clamps with it
/// too, so "did that swipe reach the end" has one answer.
#[must_use]
pub fn scrolled(from: f32, by: f32, view: f32, content: f32, scale: f32) -> f32 {
    let room = (content - view).max(0.0) * scale;
    (from + by).clamp(0.0, room)
}

type Lists<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut ScrollPosition,
        &'static ComputedNode,
        Has<ScrollsItself>,
    ),
    With<WheelScrolls>,
>;

/// A drag starting on this control belongs to the item, not the scroll view.
#[derive(Component)]
pub struct DragHandle;

type OwnsDrag = Or<(With<bevy::ui_widgets::Scrollbar>, With<DragHandle>)>;

/// Turns a wheel or a swipe into scrolling on the list under the pointer.
pub fn scroll_lists(
    mut wheels: MessageReader<PointerScroll>,
    mut drags: MessageReader<PointerDrag>,
    parents: Query<&ChildOf>,
    handles: Query<(), OwnsDrag>,
    mut lists: Lists,
    mut moved: MessageWriter<ListScrolled>,
    (paused, ui): (Option<Res<ScrollPaused>>, Option<Res<UiScale>>),
) {
    if paused.is_some_and(|paused| paused.0) {
        wheels.clear();
        drags.clear();
        return;
    }
    let ui = ui.as_deref().map_or(1.0, |ui| ui.0);
    for wheel in wheels.read() {
        let travel = match wheel.unit {
            MouseScrollUnit::Line => wheel.y * WHEEL_LINE,
            MouseScrollUnit::Pixel => wheel.y / ui,
        };
        // A wheel pushed away from the reader moves the content up, which is
        // an *increase* in the scroll offset.
        if let Some(event) = scroll_lineage(wheel.entity, -travel, false, &parents, &mut lists) {
            moved.write(event);
        }
    }
    for drag in drags.read() {
        if drag_claimed(drag.entity, &handles, &parents) {
            continue;
        }
        // A finger drags the content itself, so it goes the other way again.
        let by = -drag.delta.y / ui;
        let finger = drag.pointer.id.is_touch();
        if let Some(event) = scroll_lineage(drag.entity, by, finger, &parents, &mut lists) {
            moved.write(event);
        }
    }
}

fn drag_claimed(entity: Entity, handles: &Query<(), OwnsDrag>, parents: &Query<&ChildOf>) -> bool {
    let mut current = Some(entity);
    while let Some(e) = current {
        if handles.contains(e) {
            return true;
        }
        current = parents.get(e).ok().map(ChildOf::parent);
    }
    false
}

/// Scrolls the nearest list at or above an entity, so a gesture over a row
/// scrolls the list the row is in; answers which list moved and where to. A
/// list that [`ScrollsItself`] moves for a `finger` alone.
fn scroll_lineage(
    entity: Entity,
    by: f32,
    finger: bool,
    parents: &Query<&ChildOf>,
    lists: &mut Lists,
) -> Option<ListScrolled> {
    let mut current = Some(entity);
    while let Some(e) = current {
        if let Ok((mut position, computed, itself)) = lists.get_mut(e)
            && (finger || !itself)
        {
            let before = position.y;
            position.y = scrolled(
                position.y,
                by,
                computed.size().y,
                computed.content_size().y,
                computed.inverse_scale_factor(),
            );
            if (position.y - before).abs() > f32::EPSILON {
                return Some(ListScrolled {
                    list: e,
                    y: position.y,
                });
            }
            // An exhausted inner list must not trap a short screen's form.
            // Continue up to the first ancestor that can consume the gesture.
        }
        current = parents.get(e).ok().map(ChildOf::parent);
    }
    None
}

/// Scrolls the lists, once however many screens ask for it.
pub struct ScrollPlugin;

impl Plugin for ScrollPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ListScrolled>()
            .init_resource::<ScrollPaused>()
            .add_systems(
                Update,
                scroll_lists
                    .run_if(resource_exists::<Messages<PointerScroll>>)
                    .run_if(resource_exists::<Messages<PointerDrag>>),
            )
            .add_systems(
                PostUpdate,
                crate::scrollbars::show_when_needed
                    .after(bevy::ui::UiSystems::Layout)
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            );
    }
}

/// Adds [`ScrollPlugin`] unless another screen already did.
pub fn install(app: &mut App) {
    if !app.is_plugin_added::<ScrollPlugin>() {
        app.add_plugins(ScrollPlugin);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_and_pixel_scroll_follow_the_pointer_under_ui_scale_and_dpi() {
        use bevy::camera::{ManualTextureViewHandle, NormalizedRenderTarget};
        use bevy::picking::{
            events::Pointer,
            pointer::{Location, PointerButton, PointerId},
        };
        for ui in [0.5, 0.75, 1.0, 1.75] {
            for dpi in [1.0, 2.0] {
                let mut app = App::new();
                app.insert_resource(UiScale(ui))
                    .add_message::<PointerScroll>()
                    .add_message::<PointerDrag>()
                    .add_message::<ListScrolled>()
                    .add_systems(Update, scroll_lists);
                let scale = ui * dpi;
                let entity = app
                    .world_mut()
                    .spawn((
                        ScrollPosition::default(),
                        WheelScrolls,
                        ComputedNode {
                            size: Vec2::new(300.0, 100.0) * scale,
                            content_size: Vec2::new(300.0, 2000.0) * scale,
                            inverse_scale_factor: 1.0 / scale,
                            ..default()
                        },
                    ))
                    .id();
                let pointer = Pointer::new(
                    PointerId::Mouse,
                    Location {
                        target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                        position: Vec2::ZERO,
                    },
                );
                app.world_mut().write_message(PointerDrag {
                    entity,
                    pointer: pointer.clone(),
                    button: PointerButton::Primary,
                    distance: Vec2::new(0.0, -150.0),
                    delta: Vec2::new(0.0, -150.0),
                });
                app.update();
                let scroll = |app: &App| app.world().get::<ScrollPosition>(entity).unwrap().y * ui;
                assert!(
                    (scroll(&app) - 150.0).abs() < 1e-3,
                    "drag: UI {ui}, DPI {dpi}"
                );
                let handle = app.world_mut().spawn((DragHandle, ChildOf(entity))).id();
                let label = app.world_mut().spawn(ChildOf(handle)).id();
                app.world_mut().write_message(PointerDrag {
                    entity: label,
                    pointer: pointer.clone(),
                    button: PointerButton::Primary,
                    distance: Vec2::new(0., -50.),
                    delta: Vec2::new(0., -50.),
                });
                app.update();
                assert!(
                    (scroll(&app) - 150.).abs() < 1e-3,
                    "the item owns this drag"
                );
                app.world_mut().write_message(PointerScroll {
                    entity: label,
                    pointer,
                    unit: MouseScrollUnit::Pixel,
                    x: 0.0,
                    y: -90.0,
                    hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                    phase: bevy::input::touch::TouchPhase::Moved,
                });
                app.update();
                assert!(
                    (scroll(&app) - 240.0).abs() < 1e-3,
                    "wheel: UI {ui}, DPI {dpi}"
                );
            }
        }
    }

    #[test]
    #[allow(clippy::type_complexity)] // explicit Bevy SystemState for exercising the actual scroll ancestry
    fn a_full_or_exhausted_inner_list_passes_scroll_to_the_form() {
        use bevy::ecs::system::SystemState;
        let mut world = World::new();
        let computed = |content| ComputedNode {
            size: Vec2::new(300.0, 100.0),
            content_size: Vec2::new(300.0, content),
            inverse_scale_factor: 1.0,
            ..default()
        };
        let form = world
            .spawn((ScrollPosition::default(), computed(600.0), WheelScrolls))
            .id();
        let inner = world
            .spawn((
                ScrollPosition::default(),
                computed(100.0),
                WheelScrolls,
                ChildOf(form),
            ))
            .id();
        let mut system = SystemState::<(Query<&ChildOf>, Lists)>::new(&mut world);
        let scroll = |world: &mut World, system: &mut SystemState<(Query<&ChildOf>, Lists)>, by| {
            let (parents, mut lists) = system.get_mut(world).expect("scroll query");
            scroll_lineage(inner, by, false, &parents, &mut lists)
        };
        let moved = scroll(&mut world, &mut system, 30.0);
        assert_eq!(
            moved,
            Some(ListScrolled {
                list: form,
                y: 30.0
            })
        );
        assert!((world.get::<ScrollPosition>(form).unwrap().y - 30.0).abs() < 0.001);
        world.entity_mut(inner).insert(computed(300.0));
        scroll(&mut world, &mut system, 30.0);
        assert!((world.get::<ScrollPosition>(inner).unwrap().y - 30.0).abs() < 0.001);
        assert!((world.get::<ScrollPosition>(form).unwrap().y - 30.0).abs() < 0.001);
        world
            .entity_mut(inner)
            .insert(ScrollPosition(Vec2::new(0.0, 200.0)));
        scroll(&mut world, &mut system, 30.0);
        assert!((world.get::<ScrollPosition>(form).unwrap().y - 60.0).abs() < 0.001);
    }

    /// A list that scrolls itself is passed over, and so is every list while
    /// the screen moves under the pointer.
    #[test]
    fn a_list_that_scrolls_itself_and_a_paused_screen_are_left_alone() {
        let mut app = App::new();
        app.add_message::<PointerScroll>()
            .add_message::<PointerDrag>()
            .add_message::<ListScrolled>()
            .add_systems(Update, scroll_lists);
        let computed = ComputedNode {
            size: Vec2::new(300.0, 100.0),
            content_size: Vec2::new(300.0, 2000.0),
            inverse_scale_factor: 1.0,
            ..default()
        };
        let itself = app
            .world_mut()
            .spawn((
                ScrollPosition::default(),
                computed,
                WheelScrolls,
                ScrollsItself,
            ))
            .id();
        let list = app
            .world_mut()
            .spawn((ScrollPosition::default(), computed, WheelScrolls))
            .id();
        let wheel = |entity| PointerScroll {
            entity,
            pointer: bevy::picking::events::Pointer::new(
                bevy::picking::pointer::PointerId::Mouse,
                bevy::picking::pointer::Location {
                    target: bevy::camera::NormalizedRenderTarget::TextureView(
                        bevy::camera::ManualTextureViewHandle(1),
                    ),
                    position: Vec2::ZERO,
                },
            ),
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y: -1.0,
            hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            phase: bevy::input::touch::TouchPhase::Moved,
        };
        let y = |app: &App, e| app.world().get::<ScrollPosition>(e).unwrap().y;
        app.world_mut().write_message(wheel(itself));
        app.update();
        assert!(y(&app, itself).abs() < f32::EPSILON);
        let drag = |id| {
            let mut pointer = wheel(itself).pointer;
            pointer.id = id;
            PointerDrag {
                entity: itself,
                pointer,
                button: bevy::picking::pointer::PointerButton::Primary,
                distance: Vec2::new(0.0, -50.0),
                delta: Vec2::new(0.0, -50.0),
            }
        };
        app.world_mut()
            .write_message(drag(bevy::picking::pointer::PointerId::Mouse));
        app.update();
        assert!(y(&app, itself).abs() < f32::EPSILON, "a mouse has a wheel");
        app.world_mut()
            .write_message(drag(bevy::picking::pointer::PointerId::Touch(1)));
        app.update();
        assert!((y(&app, itself) - 50.0).abs() < f32::EPSILON);
        app.insert_resource(ScrollPaused(true));
        app.world_mut().write_message(wheel(list));
        app.update();
        assert!(y(&app, list).abs() < f32::EPSILON);
        app.insert_resource(ScrollPaused(false));
        app.world_mut().write_message(wheel(list));
        app.update();
        assert!((y(&app, list) - WHEEL_LINE).abs() < f32::EPSILON);
    }
}
