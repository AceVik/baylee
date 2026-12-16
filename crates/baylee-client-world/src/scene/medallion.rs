//! A second, smaller scale of the cloister dial for the portrait lens.
//! Keep the etched lines behind the hair, even while the model turns.
use super::{Painter, Patch, radial};
use crate::{WorldCamera, avatar::Avatar};
use baylee_world_client_core::WorldClient;
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Component)]
pub(crate) struct Medallion;

pub(super) fn mount(draw: &mut Painter) {
    let mut disk = Patch::default();
    let inner = [0.024, 0.187, 0.20, 0.52];
    let rim = [0.008, 0.032, 0.061, 0.86];
    let edge = [0.006, 0.018, 0.036, 0.];
    for i in 0..192 {
        let a = radial(i, 192);
        let b = radial((i + 1) % 192, 192);
        let p = a * 0.38;
        let q = b * 0.38;
        disk.tri_coloured(Vec3::ZERO, p, q, [inner, rim, rim]);
        disk.tri_coloured(p, a, b, [rim, edge, edge]);
        disk.tri_coloured(b, q, p, [edge, rim, rim]);
    }
    let lift = Vec3::Y * 0.002;
    for (r, width, tint) in [
        (0.335, 0.001, 0xad_8a_57),
        (0.354, 0.0018, 0xde_b4_72),
        (0.358, 0.0009, 0x93_77_56),
    ] {
        disk.band(lift, r, r + width, 192, tint);
    }
    for i in 0..96 {
        let a = radial(i, 96);
        let mid = a * 0.345 + lift;
        let major = i % 8 == 0;
        let span = a * if major { 0.019 } else { 0.004 };
        let cross = a.cross(Vec3::Y) * if major { 0.006 } else { 0.0014 };
        disk.tri(mid - span, mid + cross, mid + span, 0xfa_d9_94);
        disk.tri(mid + span, mid - cross, mid - span, 0xae_79_43);
    }
    let mesh = draw.meshes.add(disk.mesh());
    let paint = draw.materials.add(StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    let id = draw.prop(mesh, paint, Transform::IDENTITY);
    draw.commands
        .entity(id)
        .insert((Medallion, NotShadowCaster, Visibility::Hidden));
}

pub(crate) fn frame_face(
    client: Option<Res<WorldClient>>,
    camera: Query<&Transform, (With<WorldCamera>, Without<Medallion>)>,
    mut dial: Query<(&mut Transform, &mut Visibility), With<Medallion>>,
) {
    let (Some(client), Ok(camera), Ok((mut pose, mut visible))) =
        (client, camera.single(), dial.single_mut())
    else {
        return;
    };
    if client.preview_zoom <= 3. {
        visible.set_if_neq(Visibility::Hidden);
        return;
    }
    let actor = Avatar::player(client.appearance);
    let centre = Vec3::Y * actor.head_centre() + camera.forward() * 0.71;
    pose.set_if_neq(Transform {
        translation: centre,
        rotation: camera.rotation * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        scale: Vec3::splat(actor.stature()),
    });
    visible.set_if_neq(Visibility::Inherited);
}
