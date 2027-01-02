//! The edges and corners of a window that the hand pulls, and what a press on
//! a window holds. The chat's window and a call's are moved and sized by them.
//! Nothing is drawn for a grip, the pointer's shape alone says what it does.

use super::zoom::zpx;
use crate::{shellkit::pointer::Pullable, ui_button::UiButton};
use bevy::{prelude::*, window::SystemCursorIcon};

/// How deep an edge and a corner reach into the window. Inside, because the
/// window clips what it holds; the controls of its head and rail keep clear.
const EDGE: f32 = 5.0;
const CORNER: f32 = 12.0;

/// Which edges a grip pulls: 1 is right and up, -1 left and down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Side {
    pub(super) x: i8,
    pub(super) y: i8,
}

impl Side {
    /// The pointer that says which way it gives.
    const fn way(self) -> SystemCursorIcon {
        match (self.x, self.y) {
            (_, 0) => SystemCursorIcon::EwResize,
            (0, _) => SystemCursorIcon::NsResize,
            (1, 1) | (-1, -1) => SystemCursorIcon::NeswResize,
            _ => SystemCursorIcon::NwseResize,
        }
    }
}

/// The eight sides, corners last so that they lie over the edges' ends.
pub(super) const SIDES: [Side; 8] = [
    Side { x: 0, y: 1 },
    Side { x: 0, y: -1 },
    Side { x: 1, y: 0 },
    Side { x: -1, y: 0 },
    Side { x: 1, y: 1 },
    Side { x: -1, y: 1 },
    Side { x: 1, y: -1 },
    Side { x: -1, y: -1 },
];

/// The grips round a window, each with what `grip` makes of its side.
pub(super) fn grips<G: Component>(commands: &mut Commands, grip: impl Fn(Side) -> G) -> Entity {
    let round = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            ZIndex(30),
            Pickable::IGNORE,
        ))
        .id();
    for side in SIDES {
        let corner = side.x != 0 && side.y != 0;
        let deep = zpx(if corner { CORNER } else { EDGE });
        let along = |on: bool| if on { px(0) } else { Val::Auto };
        let entity = commands
            .spawn((
                grip(side),
                Pullable {
                    way: side.way(),
                    held: false,
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: along(side.x <= 0),
                    right: along(side.x >= 0),
                    top: along(side.y >= 0),
                    bottom: along(side.y <= 0),
                    width: if side.x == 0 { Val::Auto } else { deep },
                    height: if side.y == 0 { Val::Auto } else { deep },
                    ..default()
                },
                Pickable::default(),
            ))
            .id();
        commands.entity(round).add_child(entity);
    }
    round
}

/// What a press on `entity` holds: itself a grip, or words and a portrait in
/// the head. A button in the head is a press and never a grip.
fn grip_of<G: Component + Copy>(
    entity: Entity,
    grips: &Query<&G>,
    buttons: &Query<(), With<UiButton>>,
    parents: &Query<&ChildOf>,
) -> Option<G> {
    let mut at = entity;
    loop {
        if let Ok(grip) = grips.get(at) {
            return Some(*grip);
        }
        if buttons.contains(at) {
            return None;
        }
        at = parents.get(at).ok()?.parent();
    }
}

/// What tells a grip from a button under the same pointer.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Hands<'w, 's, G: Component + Copy> {
    grips: Query<'w, 's, &'static G>,
    buttons: Query<'w, 's, (), With<UiButton>>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl<G: Component + Copy> Hands<'_, '_, G> {
    pub(super) fn on(&self, entity: Entity) -> Option<G> {
        grip_of(entity, &self.grips, &self.buttons, &self.parents)
    }
}
