//! Wisps under the canopy. Only small pockets of air need to be ray marched.
//! Bevy samples the sun shadow within each volume. An orthographic lens
//! looks across the shafts, so their narrow cores also have depth-tested
//! layers of luminous dust. Both use the same local coordinates and profile.

use baylee_world_protocol::Zone;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::light::{FogVolume, NotShadowCaster, VolumetricFog};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::post_process::{bloom::Bloom, effect_stack::Vignette};
use bevy::prelude::*;
use bevy::render::{
    render_resource::{Extent3d, TextureDimension, TextureFormat},
    view::{ColorGrading, ColorGradingSection},
};

use super::{VIEW_DIRECTION, View, lighting::shaft_axis};
use crate::MotionSettings;

/// Keep the radiance mesh and its density volume in the same frame. Only
/// the canopy opening shifts, so the sun still agrees with shadow maps.
#[derive(Component)]
pub(crate) struct Shaft {
    rest: Transform,
    phase: f32,
    strength: f32,
}

impl Shaft {
    fn pose(&self, elapsed: f32) -> Transform {
        let mut pose = self.rest;
        let sweep = (0.32 * elapsed + self.phase).sin();
        let rustle = (0.93 * elapsed + self.phase * 2.7).sin();
        let depth = (0.21 * elapsed - self.phase).sin();
        pose.translation +=
            pose.right().as_vec3() * (0.19 * sweep + 0.037 * rustle) * self.strength;
        pose.scale.x *= 1. + (0.13 * depth + 0.04 * rustle) * self.strength;
        pose
    }
}

pub(crate) fn breeze(
    time: Res<Time>,
    settings: Res<MotionSettings>,
    mut shafts: Query<(&Shaft, &mut Transform)>,
) {
    for (beam, mut pose) in &mut shafts {
        let target = if settings.reduced {
            beam.rest
        } else {
            beam.pose(time.elapsed_secs_wrapped())
        };
        pose.set_if_neq(target);
    }
}

pub(super) fn install(
    commands: &mut Commands,
    parent: Entity,
    camera: Entity,
    view: View,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let portrait = view == View::Create;
    let underground = matches!(view, View::Explore(Zone::Dungeon, _));
    commands.entity(camera).insert((
        // Restrict diffusion to bright reflections, glass and luminous flecks.
        Bloom {
            intensity: if portrait {
                0.07
            } else if underground {
                0.22
            } else {
                0.17
            },
            low_frequency_boost: 0.48,
            ..Bloom::OLD_SCHOOL
        },
        Vignette {
            intensity: if portrait {
                0.29
            } else if underground {
                0.59
            } else {
                0.42
            },
            center: Vec2::splat(0.5),
            radius: 0.73,
            smoothness: 1.65,
            ..default()
        },
    ));
    let View::Explore(zone, _) = view else { return };
    let (haze, distance) = match zone {
        Zone::Town => (Color::srgb_u8(91, 124, 146), 73.0),
        Zone::Forest => (Color::srgb_u8(56, 103, 113), 67.0),
        Zone::Dungeon => (Color::srgb_u8(39, 67, 96), 59.0),
        Zone::Meadow => (Color::srgb_u8(157, 157, 120), 78.),
        Zone::Fen => (Color::srgb_u8(48, 123, 123), 56.),
        Zone::Ridge => (Color::srgb_u8(131, 72, 65), 63.),
        Zone::Capital => (Color::srgb_u8(142, 149, 161), 76.),
        Zone::Harbor => (Color::srgb_u8(166, 131, 149), 69.),
        Zone::Frost => (Color::srgb_u8(151, 188, 213), 60.),
        Zone::Gorge => (Color::srgb_u8(201, 140, 85), 68.),
        Zone::Bloom => (Color::srgb_u8(99, 69, 149), 56.),
        Zone::Summit => (Color::srgb_u8(47, 86, 126), 53.),
    };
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
            color: haze,
            // The camera is 29 m from its focus. Keep faces clear at every
            // magnification and let the next street fade into cooler air.
            falloff: FogFalloff::Linear {
                start: 30.6,
                end: distance,
            },
            ..default()
        },
        VolumetricFog {
            ambient_intensity: 0.0,
            step_count: 10,
            ..default()
        },
    ));
    let dust = materials.add(StandardMaterial {
        unlit: true,
        fog_enabled: false,
        alpha_mode: AlphaMode::Blend,
        // Filter warm dust to match the local sky. Fire and lanterns
        // keep their own spectrum even under moonlight.
        base_color: match zone {
            Zone::Dungeon => Color::linear_rgba(0.16, 0.7, 3.8, 0.82),
            Zone::Bloom => Color::linear_rgba(0.61, 0.63, 3.45, 0.74),
            Zone::Frost | Zone::Summit => Color::linear_rgba(0.4, 0.95, 3.1, 0.74),
            Zone::Fen => Color::linear_rgba(0.65, 1.08, 2.2, 0.75),
            _ => Color::linear_rgba(1.0, 0.96, 0.97, 0.90),
        },
        ..default()
    });
    shafts(
        commands,
        parent,
        zone,
        images.add(mist()),
        meshes.add(radiance()),
        dust,
    );
}

/// Locations on the ground, width across the sun and distance up to the
/// canopy. Keep the volumes narrow along the line of sight so a short ray
/// march resolves their edges without temporal jitter.
fn canopy_openings(zone: Zone) -> &'static [(f32, f32, f32, f32)] {
    match zone {
        Zone::Town => &[
            (-1.9, 5.7, 4.7, 9.8),
            (2.85, 3.15, 3.4, 10.6),
            (-1.3, -4.4, 2.85, 8.6),
            (1.4, -10.8, 4.9, 9.4),
            (-1.6, -19.2, 3.6, 8.6),
        ],
        Zone::Forest => &[
            (3.4, 20.25, 4.2, 10.2),
            (-2.1, 21.3, 3.1, 8.2),
            (-3.4, 12.2, 5.1, 11.8),
            (1.15, 5.3, 2.7, 9.6),
            (-3.7, -1.6, 3.4, 10.3),
            (3.8, -8.2, 4.95, 10.9),
            (-0.6, -14.1, 5.25, 10.2),
        ],
        Zone::Meadow => &[
            (-16., 1., 5., 10.),
            (-7., -4., 4.5, 12.),
            (2., 8., 4., 9.),
            (1., -16., 6., 12.),
            (15., 0., 4., 11.),
        ],
        Zone::Fen => &[
            (-14., 6., 5., 10.),
            (-6., -8., 6., 12.),
            (1., 10., 4., 10.),
            (9., 7., 4., 11.),
            (8., -3., 5., 11.),
            (17., -13., 5., 12.),
        ],
        Zone::Ridge => &[(-12., 1., 5., 11.), (8., -5., 4., 9.), (0., 13., 5., 10.)],
        Zone::Frost => &[
            (-7., 35., 7., 12.),
            (2., 19., 4., 13.),
            (22., 2., 6., 10.),
            (-19., -22., 5., 12.),
        ],
        Zone::Gorge => &[
            (-36., -6., 5., 11.),
            (-19., 3., 6., 12.),
            (1., 18., 5., 10.),
            (20., -23., 6., 14.),
        ],
        Zone::Bloom => &[
            (1., -37., 4., 11.),
            (8., -18., 5., 12.),
            (-2., -2., 5., 13.),
            (-34., 2., 5., 10.),
            (0., 25., 4., 12.),
            (23., 17., 4., 10.),
        ],
        Zone::Summit => &[
            (1., -31., 6., 14.),
            (5., -4., 6., 13.),
            (-28., 2., 5., 11.),
            (26., -13., 4., 14.),
        ],
        Zone::Capital => &[
            (-12., 0., 4., 10.),
            (4., 1., 4., 11.),
            (-2., -11., 4., 10.),
            (0., 12., 5., 11.),
            (12., -7., 3., 10.),
        ],
        Zone::Harbor => &[
            (-13., 5., 4., 12.),
            (1., 2., 5., 13.),
            (13., 8., 5., 11.),
            (0., -11., 4., 11.),
        ],
        Zone::Dungeon => &[
            (2.65, 18.45, 3.8, 9.0),
            (-12.7, 9.1, 2.45, 7.6),
            (-2.0, 4.7, 3.7, 9.8),
            (11.4, -0.75, 2.2, 8.3),
            (5.5, -5.4, 3.3, 10.7),
            (0.25, -10.8, 2.75, 8.6),
            (-1.25, -17.5, 5.0, 12.2),
        ],
    }
}

fn shafts(
    commands: &mut Commands,
    parent: Entity,
    zone: Zone,
    mist: Handle<Image>,
    beam: Handle<Mesh>,
    dust: Handle<StandardMaterial>,
) {
    let up = shaft_axis(zone).normalize();
    let across = up.cross(VIEW_DIRECTION).normalize();
    let rotation = Quat::from_mat3(&Mat3::from_cols(across, up, across.cross(up)));
    for &(x, z, width, length) in canopy_openings(zone) {
        let rest = Transform {
            translation: Vec3::new(x, 0.0, z) + up * (length * 0.5 - 0.7),
            rotation,
            scale: Vec3::new(width, length, 2.2),
        };
        commands.spawn((
            Name::new("Adventure · suspended dust"),
            ChildOf(parent),
            Mesh3d(beam.clone()),
            MeshMaterial3d(dust.clone()),
            NotShadowCaster,
            Pickable::IGNORE,
            rest,
            Shaft {
                rest,
                phase: x * 0.52 + z * 0.18,
                strength: match zone {
                    Zone::Dungeon => 0.19,
                    Zone::Town | Zone::Meadow | Zone::Capital | Zone::Harbor => 0.75,
                    Zone::Forest | Zone::Fen | Zone::Bloom => 1.32,
                    Zone::Ridge | Zone::Gorge => 0.45,
                    Zone::Frost | Zone::Summit => 0.84,
                },
            },
            FogVolume {
                density_texture: Some(mist.clone()),
                density_factor: 0.18,
                absorption: 0.07,
                scattering: 0.47,
                scattering_asymmetry: 0.0,
                light_intensity: match zone {
                    Zone::Town | Zone::Meadow | Zone::Capital | Zone::Harbor => 3.35,
                    Zone::Forest | Zone::Fen | Zone::Bloom => 4.7,
                    Zone::Ridge | Zone::Gorge | Zone::Frost | Zone::Summit => 3.7,
                    Zone::Dungeon => 5.8,
                },
                light_tint: match zone {
                    Zone::Dungeon | Zone::Fen => Color::srgb(0.6, 0.9, 1.0),
                    Zone::Ridge => Color::srgb(1., 0.57, 0.34),
                    Zone::Bloom => Color::srgb(0.86, 0.58, 1.),
                    Zone::Summit | Zone::Frost => Color::srgb(0.71, 0.87, 1.),
                    _ => Color::srgb(1.0, 0.94, 0.79),
                },
                ..default()
            },
        ));
    }
}

/// Compact, smooth falloff with no visible seam where the volume ends.
fn falloff(x: f32) -> f32 {
    (1.0 - x * x).max(0.0).powi(2)
}

/// Sun through several gaps in a crown. The broader veil dissipates near
/// the ground while the brightest, thinner rays run almost to the stones.
fn profile(across: f32, height: f32) -> f32 {
    let x = across * (1.0 + 0.32 * height);
    let veil = 0.21 * falloff(x)
        + 0.55 * falloff((x + 0.43) / 0.26)
        + 0.25 * falloff((x + 0.08) / 0.07)
        + 0.79 * falloff((x - 0.15) / 0.17)
        + 0.32 * falloff((x - 0.48) / 0.09)
        + 0.12 * falloff((x - 0.68) / 0.05);
    // The ground can intersect the billboards above their lower rim.
    // Fade their slope to zero at both ends to avoid a bright straight cut.
    veil * (4.0 * height * (1.0 - height)).powi(2)
}

/// Two thin layers at different depths let the near side of a beam
/// remain visible where its far side disappears behind a wall or actor.
/// The local positive Z normal faces the lens at all zoom levels.
fn radiance() -> Mesh {
    const COLS: u32 = 96;
    const ROWS: u32 = 20;
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut triangles = Vec::new();
    for (depth, energy) in [(-0.15, 0.09), (0.15, 0.072)] {
        for row in 0..=ROWS {
            let t = row as f32 / ROWS as f32;
            for col in 0..=COLS {
                let u = col as f32 / COLS as f32;
                let alpha = energy * profile(2.0 * u - 1.0, t);
                let i = positions.len() as u32;
                positions.push([u - 0.5, t - 0.5, depth]);
                colors.push([1.45, 0.91, 0.37, alpha]);
                if col < COLS && row < ROWS {
                    let above = i + COLS + 1;
                    triangles.extend([i, i + 1, above, above, i + 1, above + 1]);
                }
            }
        }
    }

    // Fine pollen catches the light at different depths. Its size follows
    // the opening, with no separate particles, clocks or draw calls.
    for i in 1..96 {
        let x = (i as f32 * 0.618_034).fract() - 0.5;
        let height = (i as f32 * 0.414_214).fract();
        let depth = (i as f32 * 0.732_051).fract() - 0.5;
        let density = profile(2.0 * x, height);
        if density < 0.15 {
            continue;
        }
        let radius = 0.002 + 0.003 * density;
        let y = height - 0.5;
        let start = positions.len() as u32;
        positions.extend([
            [x - radius, y, depth],
            [x, y - 0.54 * radius, depth],
            [x + radius, y, depth],
            [x, y + 0.54 * radius, depth],
        ]);
        colors.extend([[2.8, 1.72, 0.65, 0.75 * density]; 4]);
        triangles.extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }

    let normals = vec![[0.0_f32, 0.0, 1.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(triangles))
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
            for col in 0..SIZE.width {
                let x = 2.0 * col as f32 / (SIZE.width - 1) as f32 - 1.0;
                density.push((255.0 * profile(x, t) * falloff(depth)) as u8);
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
    use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};

    #[test]
    fn wind_only_moves_the_opening_across_the_ray_and_resets_in_reduced_motion() {
        let rest = Transform::from_rotation(Quat::from_rotation_z(0.85));
        let shaft = Shaft {
            rest,
            phase: 0.57,
            strength: 1.32,
        };
        for i in 0..150 {
            let pose = shaft.pose(i as f32 * 0.51);
            assert!(pose.translation.dot(rest.up().as_vec3()).abs() < 0.001);
            assert!(pose.translation.length() < 0.31);
            assert!((0.76..1.24).contains(&pose.scale.x));
            assert_eq!(pose.rotation, rest.rotation);
        }
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<MotionSettings>()
            .add_systems(Update, breeze);
        let id = app.world_mut().spawn((shaft, rest)).id();
        app.update();
        assert_ne!(*app.world().get::<Transform>(id).unwrap(), rest);
        app.world_mut().resource_mut::<MotionSettings>().reduced = true;
        app.update();
        assert_eq!(*app.world().get::<Transform>(id).unwrap(), rest);
    }

    #[test]
    fn both_scattering_layers_face_the_lens_and_fade_out_at_the_edges() {
        let mesh = radiance();
        let Some(Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("missing shaft geometry")
        };
        let Some(Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
            panic!("missing scattering colours")
        };
        let indices: Vec<_> = mesh.indices().unwrap().iter().collect();
        for &[a, b, c] in indices.as_chunks::<3>().0 {
            let [a, b, c] = [a, b, c].map(|i| Vec3::from(positions[i]));
            assert!((b - a).cross(c - a).z > 0.0);
        }
        let mut peaks = [0.0_f32; 2];
        for (&[x, y, z], &[red, _, _, alpha]) in positions.iter().zip(colors) {
            if red > 2.0 {
                continue; // pollen
            }
            if x.abs() >= 0.5 || y.abs() >= 0.5 {
                assert!(alpha < f32::EPSILON);
            }
            let peak = &mut peaks[usize::from(z > 0.0)];
            *peak = peak.max(red * alpha);
        }
        assert!(peaks.into_iter().all(|v| (0.08..0.15).contains(&v)));
    }

    #[test]
    fn shafts_are_already_faint_where_the_ground_cuts_the_rays() {
        for height in [0.08, 0.92] {
            let peak = (0..=96)
                .map(|column| profile(column as f32 / 48. - 1., height))
                .fold(0.0, f32::max);
            assert!(peak < 0.1);
        }
    }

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
