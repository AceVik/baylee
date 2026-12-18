//! The server and the pointer use y=0. Keep the rendered surface within
//! centimetres of that plane across the walkable square. Taller relief is
//! confined to the skyline and the inaccessible interiors of the groves.

use baylee_world_protocol::Zone;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{super::wood, roads};

fn fade(x: f32) -> f32 {
    let v = x.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

fn noise(p: Vec2) -> f32 {
    let grid = p.floor().as_ivec2();
    let at = |i: i32, j: i32| {
        let x = (grid.x + i) as u32;
        let y = (grid.y + j) as u32;
        let value =
            (x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0xa511_e9b3)).wrapping_mul(0x8515_7af5);
        let hash = (value ^ (value >> 16)).wrapping_mul(0x7feb_352d);
        (hash >> 8) as f32 / 16_777_216.0
    };
    let t = p - p.floor();
    let a = fade(t.x);
    at(0, 0)
        .lerp(at(1, 0), a)
        .lerp(at(0, 1).lerp(at(1, 1), a), fade(t.y))
}

fn town(p: Vec2, grain: f32) -> (f32, f32, f32) {
    let side = p.x.abs();
    let plaza = (6.3 - side).min(p.y + 24.6).min(10.6 - p.y);
    let south = (2.76 - side).min(11.0 + p.y);
    let main = plaza.max(south);
    let mut lane = 1.53 - (side - 17.2).abs();
    for row in [0.98, 9.79, -8.13, -14.1, -22.74] {
        lane = lane.max((1.12 - (p.y - row).abs()).min(28.0 - side));
    }
    let limit = main.max(lane) + (grain - 0.5) * 0.73;
    let stone = fade(0.58 + limit * 1.57);
    let verge = fade(1.0 + limit * 0.86);
    // A soft contact stain anchors walls, fountain, stalls and lamp bases
    // even on the side where the low sun cannot reach the ground.
    let mut clearance = p.length() - 1.52;
    for z in [-4.0, 6.0, -18.0] {
        let delta = Vec2::new((side - 9.0).abs() - 2.99, (p.y - z).abs() - 2.48);
        clearance = clearance.min(delta.max(Vec2::ZERO).length());
    }
    let stall = Vec2::new((side - 4.0).abs() - 1.45, (p.y + 7.2).abs() - 0.97);
    clearance = clearance.min(stall.max(Vec2::ZERO).length());
    for z in [-1.58, 3.52] {
        clearance = clearance.min(Vec2::new(side - 5.91, p.y - z).length());
    }
    (stone, verge, 0.42 + 0.58 * fade(clearance / 1.21))
}

fn woods(p: Vec2, grain: f32, route: Option<f32>) -> (f32, f32, f32) {
    let gate = p.distance(Vec2::new(0.0, 20.0));
    let altar = p.distance(Vec2::new(0.0, -14.0));
    let east = Vec2::new(p.x.min(0.), p.y - 6.5).length();
    // Keep the old narrow crossings and painted clearings in the centre.
    // Fade their procedural curves before the new roads take over.
    let outer = if route.is_some() {
        fade((p.abs().max_element() - 18.) / 6.)
    } else {
        0.
    };
    let distance = (wood::trail_margin(p) + 3. * outer)
        .min(gate - 1.1)
        .min(altar - 5.6)
        .min(east)
        .min(route.unwrap_or(f32::INFINITY));
    let margin = distance + (grain - 0.5) * 1.14;
    let stone = fade(6.39 - altar + (grain - 0.5) * 0.92).max(fade(3.1 - gate));
    let dirt = fade((2.62 - margin) * 0.69);
    let canopy = fade((p.x.abs() - 4.4) * 0.25);
    (stone, dirt, 1.0 - canopy * 0.51 * (1. - outer))
}

/// The compact packs stop before the northern and eastern passes opened.
pub(in crate::scene) fn compact_distance(zone: Zone, p: Vec2) -> f32 {
    let segment = |a: Vec2, b: Vec2| {
        let line = b - a;
        let along = (p - a).dot(line) / line.length_squared();
        p.distance(a + line * along.clamp(0., 1.))
    };
    match zone {
        Zone::Meadow => (p.y - 1.)
            .abs()
            .min(Vec2::new(p.x, (p.y - 1.).max(0.)).length()),
        Zone::Fen => {
            let bend = Vec2::new(-10., 6.5);
            segment(Vec2::new(-32., 6.5), bend)
                .min(segment(bend, Vec2::ZERO))
                .min(segment(Vec2::ZERO, Vec2::new(32., 0.)))
                .min(segment(Vec2::ZERO, Vec2::new(0., 32.)))
        }
        Zone::Ridge => Vec2::new(p.x.max(0.), p.y)
            .length()
            .min(Vec2::new(p.x, p.y.min(0.)).length()),
        _ => f32::INFINITY,
    }
}

fn frontier(zone: Zone, distance: f32, grain: f32) -> (f32, f32, f32) {
    let lane = distance + (grain - 0.5) * 1.25;
    let centre = fade(1.64 - lane);
    let verge = fade((2.55 - lane) * 0.84);
    // A pair of broken wheel ruts in the fields, worn causeways in the
    // fen and ochre seams through the broken paving on the crest.
    match zone {
        Zone::Meadow => {
            let rut = fade((0.37 - (lane - 0.77).abs()) * 4.);
            (
                0.,
                (verge * 0.77 + rut * 0.23 - centre * grain * 0.24).clamp(0., 1.),
                1. - rut * 0.22,
            )
        }
        Zone::Fen => (centre, verge, 0.7 + 0.3 * verge),
        Zone::Ridge => (
            (0.62 + 0.64 * grain - 0.88 * verge).clamp(0., 1.),
            1.,
            0.78 + 0.22 * verge,
        ),
        Zone::Frost => (centre * (0.32 + grain * 0.62), verge, 0.97 - 0.13 * verge),
        Zone::Gorge => (centre * grain * 0.43, verge, 0.83 + grain * 0.17),
        Zone::Bloom => (centre * (0.53 + 0.4 * grain), verge, 0.81 + 0.19 * verge),
        Zone::Summit => (
            centre.max(fade(grain * 2. - 0.8)),
            verge,
            0.78 + 0.22 * verge,
        ),
        _ => unreachable!(),
    }
}

fn paving(p: Vec2, zone: Zone, grain: f32) -> (f32, f32, f32) {
    let q = p.abs();
    let street = q.min((q - 12.).abs()).min_element();
    let plaza = zone == Zone::Capital && p.length_squared() < 64.;
    let sheen = if plaza { 1. } else { fade(3.2 - street) };
    (1., 0., 0.66 + 0.22 * sheen + grain * 0.12)
}

struct Sample {
    height: f32,
    // Interpolate weights in one opaque mesh so the edges blend without
    // transparent overlays crossing shadows, footprints or spell circles.
    weights: [f32; 4],
}

pub(super) fn relief(p: Vec2, zone: Zone, expanded: bool) -> f32 {
    let edge = p.abs().max_element() - if expanded { 24. } else { 0. };
    if zone == Zone::Dungeon {
        return -fade((edge - 24.) / 6.) * 10.;
    }
    if edge <= 31. {
        return 0.;
    }
    let hills = fade((edge - 31.) / 13.) * (1.3 + noise(p * 0.098) * 6.7);
    let ridge = fade((edge - 44.) / 25.) * (4. + noise(p * 0.038) * 14.);
    let valley = if zone == Zone::Town {
        fade(((p.y + 11.).abs() - 2.) / 7.)
    } else {
        1.
    };
    (hills + ridge) * valley
}

fn sample(p: Vec2, zone: Zone, route: Option<f32>) -> Sample {
    let grain = noise(p * 1.22) * 0.64 + noise(p * 3.17) * 0.36;
    let broad = noise(p * 0.29);
    let (stone, soil, occlusion) = match zone {
        Zone::Town => town(p, grain),
        Zone::Forest => woods(p, grain, route),
        Zone::Dungeon => (1., 0., 0.42 + 0.20 * grain),
        Zone::Meadow
        | Zone::Fen
        | Zone::Ridge
        | Zone::Frost
        | Zone::Gorge
        | Zone::Bloom
        | Zone::Summit => frontier(
            zone,
            route.unwrap_or_else(|| compact_distance(zone, p)),
            grain,
        ),
        Zone::Capital | Zone::Harbor => paving(p, zone, grain),
    };
    let moisture = fade((noise(p * 0.54) * 0.5 + broad * 0.36 + grain * 0.14 - 0.43) * 3.2);
    let tint = occlusion * (0.66 + broad * 0.28 + grain * 0.06);
    let rise = relief(p, zone, route.is_some());
    let tint = if zone == Zone::Dungeon {
        tint * (1. - 0.98 * fade((p.abs().max_element() - 24.) / 5.))
    } else {
        tint
    };
    let height = rise - (1.0 - stone) * (0.002 + 0.013 * grain);
    Sample {
        height,
        weights: [stone, soil, tint, moisture],
    }
}

fn channel(p: Vec2) -> bool {
    p.x.abs() > 2.5 && p.y > -13.0 && p.y < -9.0
}

pub(super) const QUAY: f32 = 4.;
pub(super) const EXTENT: f32 = 149.;

pub(super) fn meshes(zone: Zone, expanded: bool) -> [Mesh; 2] {
    // Stations include both exact banks and the two edges of the bridge.
    // The hills beyond the map can use a much coarser grid.
    // The wider grid retains a 37.5 cm pitch at each gate and grows only
    // 43% in vertices despite covering four times the playable area.
    let (inner, pitch): (i32, f32) = if expanded { (144, 0.375) } else { (116, 0.25) };
    let limit = inner + 26;
    let axis: Vec<_> = (-limit..=limit)
        .map(|i| {
            let extra = (i.abs() - inner).max(0) * i.signum();
            let horizon = (i.abs() - inner - 16).max(0) * i.signum();
            i as f32 * pitch + extra as f32 * (2.5 - pitch) + horizon as f32 * 5.5
        })
        .collect();
    // Sample the noise fields just once. The wider view skips alternating
    // interior stations and uses the exact same heights and surface blends.
    let routes = expanded.then(|| roads::raster(zone, &axis));
    let mut samples = Vec::with_capacity(axis.len() * axis.len());
    for &z in &axis {
        for &x in &axis {
            let route = routes.as_ref().map(|r| r[samples.len()]);
            samples.push(sample(Vec2::new(x, z), zone, route));
        }
    }
    [false, true].map(|coarse| {
        let stations: Vec<_> = (-limit..=limit)
            .filter(|&i| !coarse || i.abs() > inner || i % 2 == 0)
            .map(|i| (i + limit) as usize)
            .collect();
        mesh(zone, &axis, &stations, &samples)
    })
}

fn mesh(zone: Zone, axis: &[f32], stations: &[usize], samples: &[Sample]) -> Mesh {
    let side = stations.len();
    let mut positions = Vec::with_capacity(side * side);
    let mut colors = Vec::with_capacity(side * side);
    let mut indices = Vec::with_capacity((side - 1) * (side - 1) * 6);
    for (row, &j) in stations.iter().enumerate() {
        for (col, &i) in stations.iter().enumerate() {
            let (x, z) = (axis[i], axis[j]);
            let ground = &samples[j * axis.len() + i];
            positions.push([x, ground.height, z]);
            colors.push(ground.weights);
            if row + 1 == side || col + 1 == side {
                continue;
            }
            let next = Vec2::new(axis[stations[col + 1]], axis[stations[row + 1]]);
            if (zone == Zone::Town && channel((Vec2::new(x, z) + next) * 0.5))
                || (zone == Zone::Harbor && z >= QUAY)
            {
                continue;
            }
            let top = (row * side + col) as u32;
            let bottom = top + side as u32;
            indices.extend([top, bottom, bottom + 1, top, bottom + 1, top + 1]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    // The entire playable area has constant grid spacing. Area weighting
    // smooths its slopes without three inverse cosines per triangle.
    mesh.compute_area_weighted_normals();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_widest_ground_view_is_inside_the_landscape_even_from_a_corner() {
        // A 32:9 screen, camera slope 19.5 / length(8.7,20), plus a
        // generous allowance for the vertical framing offset and follow.
        let half = crate::camera::FAR * 0.5;
        let radius = (half * 32. / 9.).hypot(half / 0.66);
        assert!(24. + radius + 3. < EXTENT);
        for zone in baylee_world_protocol::Zone::ALL {
            assert!(relief(Vec2::splat(24.), zone, false).abs() < f32::EPSILON);
            if zone.is_wilderness() {
                assert!(relief(Vec2::splat(48.), zone, true).abs() < f32::EPSILON);
            }
        }
    }

    #[test]
    fn distant_grid_retains_the_exact_banks_bridge_and_outer_extent() {
        let [fine, far] = meshes(Zone::Town, false);
        assert!(far.count_vertices() * 2 < fine.count_vertices());
        for surface in [fine, far] {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) =
                surface.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("terrain needs positions")
            };
            assert!(
                vertices
                    .iter()
                    .any(|v| (v[0] - EXTENT).abs() < f32::EPSILON)
            );
            for x in [-2.5, 2.5] {
                for z in [-13., -9.] {
                    assert!(
                        vertices
                            .iter()
                            .any(|p| (p[0] - x).abs() + (p[2] - z).abs() < f32::EPSILON)
                    );
                }
            }
        }
    }
    #[test]
    fn painted_trunk_roads_reach_both_ends_of_each_wilderness_gate() {
        let world = baylee_world_engine::World::builtin().unwrap();
        for zone in Zone::ALL.into_iter().filter(|z| z.is_wilderness()) {
            for gate in &world.zone(zone).exits {
                for point in [gate.at, gate.edge] {
                    let p = crate::ground(point).xz();
                    assert!(roads::trail_distance(zone, p) < 0.001, "{zone:?} at {p}");
                }
            }
        }
    }

    #[test]
    fn both_expanded_grids_reach_the_wide_view_within_a_bounded_vertex_budget() {
        use bevy::mesh::VertexAttributeValues::Float32x3;
        let [near, far] = meshes(Zone::Frost, true);
        assert!(near.count_vertices() < 120_000);
        assert!(far.count_vertices() * 2 < near.count_vertices());
        for mesh in [near, far] {
            let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("no expanded terrain")
            };
            assert!(vertices.iter().any(|p| p[0] >= EXTENT + 24.));
            for &[x, y, z] in vertices {
                if x.abs().max(z.abs()) <= 48. {
                    assert!((-0.016..=0.).contains(&y));
                }
            }
        }
    }

    #[test]
    fn both_harbor_meshes_stop_exactly_at_the_sea_wall() {
        use bevy::mesh::VertexAttributeValues::Float32x3;
        for mesh in meshes(Zone::Harbor, false) {
            let Some(Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("no harbor positions")
            };
            let mut south = f32::NEG_INFINITY;
            for index in mesh.indices().unwrap().iter() {
                south = south.max(p[index][2]);
            }
            assert!((south - QUAY).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn streets_follow_the_server_bridge_and_the_ground_plane() {
        assert!(!channel(Vec2::new(2.5, -11.0)));
        assert!(channel(Vec2::new(-2.51, -11.0)));
        assert!(!channel(Vec2::new(9.0, -8.99)));
        assert!(sample(Vec2::new(0.0, -11.0), Zone::Town, None).weights[0] > 0.99);
        for zone in Zone::ALL {
            let edge = zone.radius() / 10;
            for x in -edge..=edge {
                for z in -edge..=edge {
                    let p = Vec2::new(f32::from(x), f32::from(z));
                    let route = zone.is_wilderness().then(|| roads::trail_distance(zone, p));
                    let s = sample(p, zone, route);
                    assert!((-0.016..=0.0).contains(&s.height));
                    assert!(s.weights.iter().all(|w| (0.0..=1.0).contains(w)));
                }
            }
        }
    }
}
