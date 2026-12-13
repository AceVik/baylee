//! Wisps under the canopy. Only small pockets of air need to be ray marched.
//! Bevy clips each one to the opaque scene and samples the actual sun shadow
//! at each step, so a roof or a passing traveller interrupts the shafts.

use baylee_world_protocol::Zone;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::light::{FogVolume, VolumetricFog};
use bevy::post_process::{bloom::Bloom, effect_stack::Vignette};
use bevy::prelude::*;
use bevy::render::{
    render_resource::{Extent3d, TextureDimension, TextureFormat},
    view::{ColorGrading, ColorGradingSection},
};

use super::{VIEW_DIRECTION, View, lighting::SUN};

pub(super) fn install(
    commands: &mut Commands,
    parent: Entity,
    camera: Entity,
    view: View,
    images: &mut Assets<Image>,
) {
    let portrait = view == View::Create;
    commands.entity(camera).insert((
        // Restrict diffusion to bright reflections, glass and luminous flecks.
        Bloom {
            intensity: if portrait { 0.055 } else { 0.115 },
            low_frequency_boost: 0.38,
            ..Bloom::OLD_SCHOOL
        },
        Vignette {
            intensity: if portrait { 0.29 } else { 0.42 },
            center: Vec2::new(if portrait { 0.65 } else { 0.50 }, 0.5),
            radius: 0.73,
            smoothness: 1.65,
            ..default()
        },
    ));
    let View::Explore(zone, _) = view else { return };
    let woods = zone == Zone::Forest;
    commands.entity(camera).insert((
        ColorGrading {
            shadows: ColorGradingSection {
                // Bevy pivots contrast at 0.5 in linear light. A little
                // lift keeps the cool detail in dark wood and shaded faces.
                saturation: 0.91,
                contrast: 1.012,
                lift: 0.004,
                ..default()
            },
            midtones: ColorGradingSection {
                contrast: 1.05,
                ..default()
            },
            highlights: ColorGradingSection {
                saturation: 0.94,
                ..default()
            },
            ..default()
        },
        DistanceFog {
            color: if woods {
                Color::srgb_u8(66, 102, 111)
            } else {
                Color::srgb_u8(96, 123, 143)
            },
            // The camera is 29 m from its focus. Keep faces clear at every
            // magnification and let the next street fade into cooler air.
            falloff: FogFalloff::Linear {
                start: 30.6,
                end: if woods { 50.0 } else { 57.0 },
            },
            ..default()
        },
        VolumetricFog {
            ambient_intensity: 0.0,
            step_count: 10,
            ..default()
        },
    ));
    shafts(commands, parent, zone, images.add(mist()));
}

/// Locations on the ground, width across the sun and distance up to the
/// canopy. Keep the volumes narrow along the line of sight so a short ray
/// march resolves their edges without temporal jitter.
fn shafts(commands: &mut Commands, parent: Entity, zone: Zone, mist: Handle<Image>) {
    let openings: &[(f32, f32, f32, f32)] = match zone {
        Zone::Town => &[
            (-2.35, 5.85, 3.9, 9.2),
            (1.42, 1.0, 3.25, 10.1),
            (-2.9, -6.3, 2.45, 7.9),
            (2.65, -12.1, 4.9, 9.4),
            (-1.6, -19.2, 3.6, 8.6),
        ],
        Zone::Forest => &[
            (2.7, 18.4, 3.6, 10.2),
            (-3.4, 12.2, 5.1, 11.8),
            (1.15, 5.3, 2.7, 9.6),
            (-3.7, -1.6, 3.4, 10.3),
            (3.8, -8.2, 4.95, 10.9),
            (-0.6, -14.1, 5.25, 10.2),
        ],
    };
    let up = SUN.normalize();
    let across = up.cross(VIEW_DIRECTION).normalize();
    let rotation = Quat::from_mat3(&Mat3::from_cols(across, up, across.cross(up)));
    for &(x, z, width, length) in openings {
        commands.spawn((
            Name::new("Adventure · sunlit mist"),
            ChildOf(parent),
            Transform {
                translation: Vec3::new(x, 0.0, z) + up * (length * 0.5 - 0.7),
                rotation,
                scale: Vec3::new(width, length, 2.2),
            },
            FogVolume {
                density_texture: Some(mist.clone()),
                density_factor: 0.18,
                absorption: 0.07,
                scattering: 0.47,
                scattering_asymmetry: 0.0,
                light_intensity: if zone == Zone::Town { 3.35 } else { 4.7 },
                light_tint: Color::srgb(1.0, 0.94, 0.79),
                ..default()
            },
        ));
    }
}

/// Compact, smooth falloff with no visible seam where the volume ends.
fn falloff(x: f32) -> f32 {
    (1.0 - x * x).max(0.0).powi(2)
}

/// One shared 27 KiB volume. A wide veil and several thinner streaks of
/// illuminated dust taper towards the canopy and dissipate near the ground.
fn mist() -> Image {
    const SIZE: Extent3d = Extent3d {
        width: 96,
        height: 24,
        depth_or_array_layers: 12,
    };
    let mut density =
        Vec::with_capacity((SIZE.width * SIZE.height * SIZE.depth_or_array_layers) as usize);
    for slice in 0..SIZE.depth_or_array_layers {
        let depth = 2.0 * slice as f32 / (SIZE.depth_or_array_layers - 1) as f32 - 1.0;
        for row in 0..SIZE.height {
            let t = row as f32 / (SIZE.height - 1) as f32;
            let height = (4.0 * t * (1.0 - t)).sqrt();
            for col in 0..SIZE.width {
                let x = (2.0 * col as f32 / (SIZE.width - 1) as f32 - 1.0) * (1.0 + 0.32 * t);
                let veil = 0.18 * falloff(x)
                    + 0.56 * falloff((x + 0.43) / 0.26)
                    + 0.25 * falloff((x + 0.08) / 0.07)
                    + 0.79 * falloff((x - 0.15) / 0.17)
                    + 0.32 * falloff((x - 0.48) / 0.09)
                    + 0.12 * falloff((x - 0.68) / 0.05);
                density.push((255.0 * veil * height * falloff(depth)) as u8);
            }
        }
    }
    let mut image = Image::new(
        SIZE,
        TextureDimension::D3,
        density,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scattering_has_a_bright_core_but_dies_away_on_all_six_faces() {
        let mist = mist();
        let size = mist.texture_descriptor.size;
        let density = mist.data.unwrap();
        assert!(density.iter().any(|&v| v > 200));
        for (index, value) in density.into_iter().enumerate() {
            let index = index as u32;
            let x = index % size.width;
            let y = index / size.width % size.height;
            let z = index / size.width / size.height;
            if x == 0
                || y == 0
                || z == 0
                || x + 1 == size.width
                || y + 1 == size.height
                || z + 1 == size.depth_or_array_layers
            {
                assert_eq!(value, 0);
            }
        }
    }
}
