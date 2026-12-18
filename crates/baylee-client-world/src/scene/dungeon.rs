//! Echo Vault. Walls and pillars are constructed directly over the validated
//! collision geometry. The renderer never maintains a second room layout.
mod ornament;

use super::{Painter, Patch, Scatter, fire, radial};
use baylee_world_protocol::Footprint;
use bevy::prelude::*;

const IRON: u32 = 0x22_2b_36;
const GILT: u32 = 0xc9_8d_43;
const STONE: [u32; 6] = [
    0x59_63_69, 0x68_6b_72, 0x52_59_60, 0x76_79_77, 0x50_5a_65, 0x49_51_5d,
];

/// A sequence of offset courses with a worn coping and a narrow brass course.
/// Each local piece lies on +X. Rotation of the complete piece preserves grain.
pub(super) fn wall(length: f32, depth: f32, rng: &mut Scatter) -> Patch {
    const BLOCK_HEIGHT: f32 = 0.308;
    const MORTAR: f32 = 0.01;
    let mut stone = Patch::default();
    let up = Vec3::Y;
    let edge = length * 0.5;
    stone.block(up * 0.82, Vec3::new(length, 1.64, depth * 0.90), IRON);
    for row in 0..5 {
        let mut x = -edge;
        let y = 0.205 + row as f32 * (BLOCK_HEIGHT + MORTAR);
        while x < edge - 0.01 {
            let width = (if row % 2 == 1 && x <= -edge {
                0.38
            } else {
                rng.range(0.66, 1.18)
            })
            .min(edge - x);
            let block = Vec3::new(x + width * 0.5, y, 0.);
            let extent = Vec3::new(width * 0.987, BLOCK_HEIGHT, depth * rng.range(0.985, 1.035));
            stone.block(block, extent, rng.pick(&STONE));
            x += width;
        }
    }
    for (y, h, extra, paint) in [
        (0.11, 0.22, 0.19, IRON),
        (0.245, 0.045, 0.14, GILT),
        (1.54, 0.06, 0.07, IRON),
        (1.60, 0.03, 0.10, GILT),
        (1.69, 0.14, 0.18, 0x37_42_50),
    ] {
        stone.block(up * y, Vec3::new(length, h, depth + extra), paint);
    }
    let count = (length / 1.26).ceil().max(1.) as u32;
    let pitch = length / count as f32;
    for i in 0..count {
        let p = Vec3::new(-edge + (i as f32 + 0.5) * pitch, 1.84, 0.);
        stone.block(
            p,
            Vec3::new(pitch * 0.992, 0.162, depth + 0.21),
            rng.pick(&STONE),
        );
        if i % 3 == 0 {
            stone.block(
                p + up * 0.09,
                Vec3::new(0.12_f32.min(pitch), 0.025, depth + 0.22),
                GILT,
            );
        }
    }
    stone
}

/// Fluted shaft and inlaid top with a broken, stepped crown.
pub(super) fn column(radius: f32) -> Patch {
    let mut art = Patch::default();
    let y = Vec3::Y;
    let r = radius;
    art.stem(y * 0.2, y * 3.35, r * 0.76, r * 0.65, 16, 0x42_53_60);
    for (base, h, w, colour) in [
        (0., 0.22, 1., IRON),
        (0.22, 0.18, 0.92, 0x72_78_7a),
        (0.4, 0.055, 0.9, GILT),
        (0.46, 0.22, 0.8, IRON),
        (2.81, 0.10, 0.75, GILT),
        (2.92, 0.24, 0.82, IRON),
        (3.17, 0.17, 1.0, 0x72_78_7a),
        (3.345, 0.06, 0.91, GILT),
        (3.41, 0.17, 0.87, IRON),
    ] {
        art.column(y * base, h, r * w, 16, colour);
    }
    for i in 0..12 {
        let v = radial(i, 12) * r;
        art.stem(
            v * 0.741 + y * 0.65,
            v * 0.663 + y * 2.83,
            r * 0.061,
            r * 0.043,
            5,
            0x82_88_84,
        );
    }
    ornament::crown(&mut art, r);
    art
}

/// Each leaf of the compass rose occupies its own sector. The bright and
/// dark enamel facets meet along a single ray from the hub to the point.
fn rose(art: &mut Patch, at: Vec3, radius: f32) {
    let rim = at + Vec3::Y * 0.012;
    for (inner, outer, paint) in [
        (0.982, 1.0, GILT),
        (0.903, 0.982, IRON),
        (0.885, 0.903, GILT),
        (0.662, 0.677, GILT),
        (0.598, 0.61, IRON),
        (0.207, 0.222, GILT),
        (0.145, 0.207, IRON),
        (0.123, 0.145, 0x52_aa_a8),
    ] {
        art.band(rim, inner * radius, outer * radius, 96, paint);
    }
    let centre = rim + Vec3::Y * 0.005;
    for i in 0..24 {
        let ray = radial(i, 24) * radius;
        let tangent = Vec3::Y.cross(ray);
        let (length, width, shade, glint) = if i % 3 == 0 {
            (0.855, 0.044, 0x9b_6b_42, 0xff_d8_86)
        } else {
            (0.56, 0.028, 0x27_58_68, 0x7d_b9_ac)
        };
        let root = centre + ray * 0.235;
        let tip = centre + ray * length;
        let shoulder = centre + ray * 0.365;
        art.tri(root, shoulder - tangent * width, tip, shade);
        art.tri(root, tip, shoulder + tangent * width, glint);
        let bolt = centre + ray * 0.942;
        let along = ray * 0.027;
        let across = tangent * 0.012;
        art.quad(
            bolt - along,
            bolt - across,
            bolt + along,
            bolt + across,
            glint,
        );
    }
}

/// Half extents in world XZ. A narrow wall can be tens of metres long.
#[derive(Component)]
pub(crate) struct Wall(pub(super) Vec2);

impl Wall {
    /// Clip the sight line against both sides of the footprint. Only the
    /// part between the traveller's feet and the coping can be occluded.
    pub(super) fn crossed(
        &self,
        delta: Vec2,
        direction: Vec2,
        rise: f32,
        height: f32,
        margin: f32,
    ) -> bool {
        let half = self.0 + Vec2::splat(0.32 + margin);
        let mut enter = 0.0_f32;
        let mut leave = height / rise.max(0.01);
        for axis in 0..2 {
            let speed = direction[axis];
            if speed.abs() < f32::EPSILON {
                if delta[axis].abs() > half[axis] {
                    return false;
                }
            } else {
                let a = (delta[axis] - half[axis]) / speed;
                let b = (delta[axis] + half[axis]) / speed;
                enter = enter.max(a.min(b));
                leave = leave.min(a.max(b));
            }
        }
        enter < leave
    }
}

/// Cut long runs into independently fadeable stretches. Leave the far
/// section and its torch standing when the near one crosses the lens.
fn masonry(draw: &mut Painter, start: Vec3, end: Vec3, rng: &mut Scatter, mounts: &mut Vec<Vec3>) {
    let size = end - start;
    let length = size.x.max(size.z);
    let depth = size.x.min(size.z);
    let count = (length / 4.5).ceil().max(1.0) as u32;
    let span = length / count as f32;
    let across = size.x >= size.z;
    let (axis, rotation, extent) = if across {
        (Vec3::X, Quat::IDENTITY, Vec2::new(span, depth))
    } else {
        (
            Vec3::Z,
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            Vec2::new(depth, span),
        )
    };
    for i in 0..count {
        let offset = (i as f32 + 0.5) * span - length * 0.5;
        let centre = (start + end) * 0.5 + axis * offset;
        let pose = Transform::from_translation(centre).with_rotation(rotation);
        let mut section = wall(span, depth, rng);
        ornament::frieze(&mut section, span, depth);
        let id = ornament::mount(draw, section, pose, span * 0.5, 1.96);
        draw.commands.entity(id).insert(Wall(extent * 0.5));
        if across {
            mounts.retain(|&anchor| {
                if (anchor.z - end.z).abs() < 0.001 && (anchor.x - centre.x).abs() <= span * 0.5 {
                    fire::sconce(draw, id, anchor);
                    return false;
                }
                true
            });
        }
    }
}

pub(super) fn paint(draw: &mut Painter, obstacles: &[Footprint]) {
    let mut rng = Scatter(0xe92c_0347);
    let mut floor = Patch::default();
    let mut mounts = fire::sconces(obstacles).into_iter().flatten().collect();
    for &one in obstacles {
        match one {
            Footprint::Rect { min, max } => {
                masonry(
                    draw,
                    crate::ground(min),
                    crate::ground(max),
                    &mut rng,
                    &mut mounts,
                );
            }
            Footprint::Disc { center, radius } => {
                let r = f32::from(radius) * 0.1;
                ornament::mount(
                    draw,
                    column(r),
                    Transform::from_translation(crate::ground(center)),
                    r,
                    3.8,
                );
            }
        }
    }
    for (z, r) in [(-17.5, 4.35), (20., 2.85), (5., 1.72), (-5., 1.72)] {
        rose(&mut floor, Vec3::Z * z, r);
    }
    for i in -5..=5 {
        for sign in [-1., 1.] {
            let at = Vec3::new(i as f32 * 4., 0.007, sign * 21.85);
            floor.floor(at, Vec2::new(3.96, 0.14), IRON);
            floor.floor(at + Vec3::Y * 0.004, Vec2::new(3.92, 0.028), GILT);
        }
    }
    draw.inlay(floor, Vec3::ZERO);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_wall_fades_only_where_it_intersects_the_sight_line() {
        let wall = Wall(Vec2::new(16.0, 0.6));
        let camera = Vec2::new(8.7, 20.0);
        let blocked = |x, z| {
            wall.crossed(
                Vec2::new(x, z),
                camera.normalize(),
                19.5 / camera.length(),
                1.96,
                0.,
            )
        };
        assert!(blocked(-14.0, 1.1));
        assert!(!blocked(0.0, 7.0));
        assert!(!blocked(0.0, -2.0));
        assert!(!blocked(-16.5, 1.1));
        assert!(wall.crossed(Vec2::Y, Vec2::Y, 1.0, 1.96, 0.));
        assert!(!wall.crossed(Vec2::new(-17.0, 1.0), Vec2::Y, 1.0, 1.96, 0.));
    }

    #[test]
    fn a_bracket_disappears_and_returns_with_its_own_wall_section() {
        use crate::{
            WorldCamera,
            actors::Hero,
            scene::{Cover, occlusion},
        };
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<crate::MotionSettings>()
            .init_resource::<Time>()
            .add_systems(Update, occlusion);
        let world = app.world_mut();
        let hero = world.spawn((Hero, Transform::IDENTITY)).id();
        world.spawn((
            WorldCamera,
            Transform::from_xyz(8.7, 19.5, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        let mut segment = |x| {
            let wall = world
                .spawn((
                    Wall(Vec2::new(1.75, 0.6)),
                    Cover {
                        radius: 1.75,
                        height: 1.96,
                        transparent: false,
                    },
                    Transform::from_xyz(x, 0.0, 1.3),
                ))
                .id();
            world.spawn((fire::Mount(wall), Visibility::Inherited)).id()
        };
        let near = segment(0.0);
        let far = segment(3.5);
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(near),
            Some(&Visibility::Hidden)
        );
        assert_eq!(
            app.world().get::<Visibility>(far),
            Some(&Visibility::Inherited)
        );
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation
            .z = 3.0;
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(near),
            Some(&Visibility::Inherited)
        );
    }

    #[test]
    fn the_compass_rose_is_visible_from_above_on_every_facet() {
        use bevy::mesh::VertexAttributeValues::Float32x3;
        let mut art = Patch::default();
        rose(&mut art, Vec3::ZERO, 4.35);
        let mesh = art.mesh();
        let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
            panic!("missing inlay normals")
        };
        assert!(!normals.is_empty() && normals.iter().all(|n| n[1] > 0.99));
    }
    #[test]
    fn short_wall_at_the_schema_limit_keeps_finite_faces() {
        use bevy::mesh::VertexAttributeValues::Float32x3;
        for piece in [
            wall(0.10, 0.10, &mut Scatter(1)),
            wall(48., 2., &mut Scatter(1)),
            column(0.1),
        ] {
            let mesh = piece.mesh();
            let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!("missing normals")
            };
            assert!(normals.iter().all(|n| Vec3::from(*n).is_normalized()));
            assert!(normals.len() < 24000);
        }
    }
}
