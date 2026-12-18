//! Rings of undergrowth between the old clearing and the woodland camps.
use super::{Painter, Patch, Scatter, garden, radial, terrain, wood};
use baylee_world_protocol::{Footprint, Point, Snapshot, Zone};
use bevy::prelude::*;

// Keep anything tall or solid inside a server obstacle. The prop kit
// already owns the lodge, camp, ruined pillars and single named trees.
fn copses(draw: &mut Painter, snapshot: &Snapshot, rng: &mut Scatter) {
    for &obstacle in &snapshot.obstacles {
        let Footprint::Disc { center, radius } = obstacle else {
            continue;
        };
        if center.within(Point::COMPACT)
            || snapshot
                .scenery
                .iter()
                .any(|prop| center.distance_squared(prop.at) <= i64::from(radius).pow(2))
        {
            continue;
        }
        let at = crate::ground(center);
        let width = (f32::from(radius) * 0.1).min(3.);
        let mut crown = garden::Planting::default();
        let mut herbs = garden::Planting::default();
        let mut slate = Patch::default();
        // The coppice opens onto the nearest path. Place taller trees
        // behind the beech so its low forks remain visible on approach.
        let colour = if at.z < 0. {
            [0x39_1c_26, 0x8c_36_26, 0xe7_91_47]
        } else {
            [0x14_31_2f, 0x32_64_47, 0x96_af_50]
        };
        garden::tree(
            &mut crown,
            Vec3::ZERO,
            rng.range(1.19, 1.57) * width.min(1.),
            colour,
            rng,
        );
        let open = (0..12)
            .min_by(|a, b| {
                let distance =
                    |i| terrain::trail_distance(Zone::Forest, (at + radial(i, 12) * width).xz());
                distance(*a).total_cmp(&distance(*b))
            })
            .unwrap_or(0);
        for i in 0..5 {
            let v = radial(open * 5 + i * 12, 60);
            let p = v * width * rng.range(0.53, 0.79);
            if width > 1.5 && (i == 2 || i == 3) {
                let scale = if i == 2 {
                    rng.range(0.95, 1.22)
                } else {
                    rng.range(0.62, 0.86)
                };
                garden::pine(&mut crown, p, scale, rng);
            }
            let rock = Vec3::new(0.32, rng.range(0.09, 0.28), 0.31) * width;
            wood::slate(&mut slate, p, rock, rng);
        }
        garden::leaf_litter(&mut herbs, Vec3::ZERO, rng);
        for i in 0..13 {
            let turn = open * 13 + i * 12;
            let p = radial(turn, 156) * width * rng.range(0.71, 1.03);
            let scale = rng.range(0.42, 1.08);
            if (2..=11).contains(&i) {
                garden::shrub(&mut herbs, p, scale, rng);
            } else {
                garden::flowering_bush(&mut herbs, p, scale * 0.67, rng);
            }
        }
        draw.detail(slate, at);
        garden::bed(draw, herbs, at);
        garden::canopy(draw, crown, at, width + 1.4, 7.8);
    }
}

fn mushrooms(art: &mut Patch, at: Vec3, rng: &mut Scatter) {
    let dye = rng.pick(&[0xbe_44_28, 0xef_95_42, 0xab_54_37]);
    for i in 0..4 {
        let foot = at + radial(i, 4) * rng.range(0.04, 0.19);
        let height = rng.range(0.09, 0.23);
        let peak = foot + Vec3::Y * height;
        art.stem(foot, peak, 0.035, 0.018, 5, 0xe5_d1_9f);
        let cap = Vec3::new(0.67, 0.35, 0.67) * height;
        art.bud(peak, cap, dye);
        art.bud(peak + cap.y * Vec3::Y, cap * 0.23, 0xff_d9_96);
    }
}

/// One local batch per clearing. Only low, traversable plants and little
/// stones appear on the walkable ground. Cull the close detail with zoom.
fn clearing(draw: &mut Painter, snapshot: &Snapshot, at: Vec3, rng: &mut Scatter) {
    let mut herbs = garden::Planting::default();
    let mut floor = Patch::default();
    let mut planted = false;
    let mut rocks = false;
    for _ in 0..56 {
        let p = Vec3::new(rng.range(-6., 6.), -0.01, rng.range(-6., 6.));
        let spot = at + p;
        let point = Point {
            x: (spot.x * 10.).round() as i16,
            z: (spot.z * 10.).round() as i16,
        };
        let distance = terrain::trail_distance(Zone::Forest, spot.xz());
        if distance < 1.94 || snapshot.obstacles.iter().any(|o| o.blocks(point, point, 0)) {
            continue;
        }
        planted = true;
        let meadow = (0.74 * spot.x + 0.18 * spot.z).sin() + (0.67 * spot.z).cos();
        let size = rng.range(0.76, 1.21) + 0.21 * meadow;
        garden::tuft(&mut herbs, p, size, rng);
        herbs.nearby(|plants| {
            let radius = rng.range(0.37, 0.86);
            let count = if meadow > 0.52 { 5 } else { 2 };
            let phase = rng.0 % 37;
            for i in 0..count {
                let offset = radial(phase + i * 14, 37) * rng.range(0.12, radius);
                garden::tuft(plants, p + offset, size * rng.range(0.61, 0.97), rng);
            }
        });
        if rng.unit() < 0.12 {
            rocks = true;
            wood::slate(&mut floor, p, Vec3::new(0.25, 0.14, 0.18) * size, rng);
            if distance < 2.85 || rng.unit() < 0.35 {
                mushrooms(&mut floor, p + Vec3::X * 0.24, rng);
            } else {
                garden::flowering_bush(&mut herbs, p, size * 0.56, rng);
            }
        }
    }
    if planted {
        garden::bed(draw, herbs, at);
    }
    if rocks {
        draw.detail(floor, at);
    }
}

pub(super) fn paint(draw: &mut Painter, snapshot: &Snapshot) {
    let mut rng = Scatter(0x7d1a_1c65);
    copses(draw, snapshot, &mut rng);
    for row in -4..4 {
        for col in -4..4 {
            let at = Vec3::new(col as f32 * 12. + 6., 0., row as f32 * 12. + 6.);
            if at.xz().abs().max_element() < 24. {
                continue;
            }
            clearing(draw, snapshot, at, &mut rng);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Cover, lod::Detail};

    #[test]
    fn outer_woodland_culls_by_sector_and_only_places_trees_on_bare_obstacles() {
        let snapshot = crate::tests::snapshot(Zone::Forest);
        let mut world = World::new();
        let parent = world.spawn_empty().id();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        {
            let mut commands = world.commands();
            let mut draw = Painter::new(&mut commands, parent, &mut meshes, &mut materials);
            paint(&mut draw, &snapshot);
        }
        world.flush();
        let expected = snapshot
            .obstacles
            .iter()
            .filter_map(|&obstacle| {
                let Footprint::Disc { center, radius } = obstacle else {
                    return None;
                };
                (!center.within(Point::COMPACT)
                    && snapshot
                        .scenery
                        .iter()
                        .all(|prop| prop.at.distance_squared(center) > i64::from(radius).pow(2)))
                .then(|| crate::ground(center))
            })
            .collect::<Vec<_>>();
        assert!(!expected.is_empty());
        let mut trees = world.query_filtered::<&Transform, With<Cover>>();
        assert_eq!(trees.iter(&world).count(), expected.len());
        for at in expected {
            assert!(trees.iter(&world).any(|pose| pose.translation == at));
        }
        let mut lod = world.query::<&Detail>();
        assert!(lod.iter(&world).count() >= 48);
        assert!(world.entities().count_spawned() < 140);
        let vertices = meshes
            .iter()
            .map(|(_, mesh)| mesh.count_vertices())
            .sum::<usize>();
        assert!(
            vertices < 800_000,
            "{vertices} vertices in the outer forest"
        );
    }
}
