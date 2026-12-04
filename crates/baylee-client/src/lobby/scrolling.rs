//! The lobby's scrolling lists, and where each one was left.
//!
//! The scrolling itself is the kit's (`baylee_client_kit::scroll`): a wheel or
//! a swipe moves the nearest [`WheelScrolls`] list under the pointer and says
//! so with a [`ListScrolled`]. What is the lobby's is which list that was
//! ([`Scrollable`]) and the memory of where each was left ([`Scrolled`]).

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

pub(crate) use baylee_client_kit::scroll::WHEEL_LINE;
use baylee_client_kit::scroll::{ListScrolled, WheelScrolls};

/// A list that scrolls its own contents, and which one it is.
///
/// `Overflow::scroll_y` only *clips*: Bevy moves the content when
/// [`ScrollPosition`] changes and nothing changes it on its own. The kit's
/// wheel moves it ([`WheelScrolls`]); without that a sixty-row result list
/// would simply end at the bottom of the panel with no way to reach the rest.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
#[require(WheelScrolls)]
pub(crate) struct Scrollable(pub(crate) List);

mod memory;
pub(crate) use memory::{List, Scrolled};

/// Notes where a gesture left a remembered list, in the frame it moved.
///
/// Every list the wheel moved, the picker's sets included, which
/// `scrollbars::remember` passes over when something else moves them.
pub(crate) fn remember_wheel(
    mut moved: MessageReader<ListScrolled>,
    lists: Query<&Scrollable>,
    mut memory: Option<ResMut<Scrolled>>,
) {
    for event in moved.read() {
        if let (Some(memory), Ok(which)) = (memory.as_deref_mut(), lists.get(event.list)) {
            memory.set(which.0, event.y);
        }
    }
}

#[cfg(test)]
mod scrolling_tests {
    use super::*;

    /// A wheel on a remembered list is remembered in the frame it moved.
    #[test]
    fn the_wheel_moves_a_list_and_the_lobby_remembers_where() {
        let mut app = App::new();
        app.init_resource::<Scrolled>()
            .add_message::<PointerScroll>()
            .add_message::<PointerDrag>()
            .add_message::<ListScrolled>()
            .add_systems(
                Update,
                (
                    baylee_client_kit::scroll::scroll_lists,
                    remember_wheel.after(baylee_client_kit::scroll::scroll_lists),
                ),
            );
        let computed = ComputedNode {
            size: Vec2::new(300.0, 100.0),
            content_size: Vec2::new(300.0, 2000.0),
            inverse_scale_factor: 1.0,
            ..default()
        };
        let list = app
            .world_mut()
            .spawn((ScrollPosition::default(), computed, Scrollable(List::Table)))
            .id();
        let pointer = bevy::picking::events::Pointer::new(
            bevy::picking::pointer::PointerId::Mouse,
            bevy::picking::pointer::Location {
                target: bevy::camera::NormalizedRenderTarget::TextureView(
                    bevy::camera::ManualTextureViewHandle(1),
                ),
                position: Vec2::ZERO,
            },
        );
        app.world_mut().write_message(PointerScroll {
            entity: list,
            pointer,
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y: -2.0,
            hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            phase: bevy::input::touch::TouchPhase::Moved,
        });
        app.update();
        let y = app.world().get::<ScrollPosition>(list).unwrap().y;
        assert!((y - 2.0 * WHEEL_LINE).abs() < f32::EPSILON);
        let remembered = app.world().resource::<Scrolled>().get(List::Table);
        assert!(
            (remembered - y).abs() < f32::EPSILON,
            "{remembered} against {y}"
        );
    }
}
