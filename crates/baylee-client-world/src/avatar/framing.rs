//! A conservative screen-space test for animated actors. The Adventure camera
//! looks diagonally down the map, so horizontal world distance alone would
//! reject actors that are still visible near the corners of a wide monitor.

use baylee_world_client_core::WorldClient;
use bevy::{camera::ScalingMode, prelude::*, window::PrimaryWindow};

use crate::{WorldCamera, actors::Person};

/// The interpolated root and gait continue to follow the server everywhere.
/// Do the test before dressing so faraway inhabitants need no meshes until
/// the player approaches them. Neither portraits nor the hero are culled.
pub(super) fn visibility(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Transform, &Projection), With<WorldCamera>>,
    client: Option<Res<WorldClient>>,
    mut figures: Query<(&Person, &Transform, &mut Visibility)>,
) {
    let speaker = client
        .as_deref()
        .and_then(|c| c.dialogue)
        .map(Person::Inhabitant);
    let bounds = camera.single().ok().and_then(|(pose, lens)| {
        let size = windows.single().ok()?.size();
        let Projection::Orthographic(lens) = lens else {
            return None;
        };
        let ScalingMode::FixedVertical { viewport_height } = lens.scaling_mode else {
            return None;
        };
        if size.min_element() <= 0. {
            return None;
        }
        let half = 0.5 * viewport_height * lens.scale * size / size.y;
        // Room for outstretched wings, hair, shadow and a step of motion.
        Some((
            pose.translation,
            pose.rotation.inverse(),
            half + Vec2::splat(4.5),
        ))
    });
    for (&id, root, mut visible) in &mut figures {
        if id == Person::Me {
            continue;
        }
        let outside = bounds.is_some_and(|(origin, to_camera, half)| {
            let at = to_camera * (root.translation - origin);
            at.truncate().abs().cmpgt(half).any()
        });
        visible.set_if_neq(if outside && speaker != Some(id) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
