//! The character stands in front of a window in a brass dial. Its painted
//! view sits behind the metalwork and the moving motes, clear of their shadows.
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    light::NotShadowCaster,
    prelude::*,
};

use super::{BRONZE, GOLD, Painter, Patch, radial};

fn landscape() -> Option<Image> {
    match Image::from_buffer(
        include_bytes!("../../../../baylee-client/assets/world/icons/vista.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    ) {
        Ok(image) => Some(image),
        Err(error) => {
            error!("Cannot open the Adventure vista, using the enamel backing: {error}");
            None
        }
    }
}

pub(super) fn window(draw: &mut Painter, images: &mut Assets<Image>) {
    if let Some(view) = landscape() {
        let surface = draw.meshes.add(Circle::new(1.456).mesh().resolution(128));
        let paint = draw.materials.add(StandardMaterial {
            base_color_texture: Some(images.add(view)),
            base_color: Color::srgb(0.82, 0.88, 0.93),
            unlit: true,
            ..default()
        });
        let id = draw.prop(surface, paint, Transform::from_xyz(0.0, 0.74, -1.72));
        draw.commands.entity(id).insert(NotShadowCaster);
    }
    let mut brass = Patch::default();
    for i in 0..48 {
        let rim = radial(i, 48);
        let side = Vec3::Y.cross(rim);
        let socket = rim * 1.335 - Vec3::Y * 0.055;
        let tint = if i % 4 == 0 { GOLD } else { BRONZE };
        brass.bud(socket, Vec3::splat(0.02), tint);
        let anchor = rim * 1.494 - Vec3::Y * 0.188;
        let rise = Vec3::Y * 0.067;
        let join = anchor + rim * 0.038 - rise;
        let width = side * 0.082;
        brass.tri(anchor, join - width, join, BRONZE);
        brass.tri(anchor, join, join + width, tint);
        brass.tri(join - width, anchor - rise * 2.0, join, 0x5d_39_2e);
        brass.tri(join, anchor - rise * 2.0, join + width, BRONZE);
    }
    // A row of raised settings, each with a separate cut-glass centre.
    for i in 0..8 {
        let spoke = radial(i, 8);
        let normal = Vec3::new(spoke.x, spoke.z, 0.);
        let at = Vec3::new(0., 0.74, -1.41) + normal * 1.45;
        let side = normal.cross(Vec3::Z);
        let peak = at + Vec3::Z * 0.037;
        for sign in [-1., 1.] {
            let tip = at + normal * 0.098 * sign;
            let left = at - 0.067 * side * sign;
            let right = at + 0.067 * side * sign;
            brass.tri(left, tip, peak, BRONZE);
            brass.tri(tip, right, peak, GOLD);
        }
        brass.bud(peak, Vec3::new(0.034, 0.042, 0.029), 0x2d_a8_a3);
    }
    let trim = draw.meshes.add(brass.mesh());
    let metal = draw.materials.add(StandardMaterial {
        metallic: 0.55,
        perceptual_roughness: 0.39,
        ..super::super::matte()
    });
    draw.prop(trim, metal, Transform::IDENTITY);
}

#[cfg(test)]
mod tests {
    #[test]
    fn dial_window_uses_square_art() {
        let view = super::landscape().expect("bundled Adventure landscape");
        assert_eq!(view.width(), view.height());
        assert!(view.width() >= 768);
    }
}
