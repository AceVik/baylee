//! The server and the pointer use y=0. Keep the rendered surface within
//! centimetres of that plane across the walkable square. Taller relief is
//! confined to the skyline and the inaccessible interiors of the groves.

use baylee_world_protocol::Zone;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::super::wood;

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

fn woods(p: Vec2, grain: f32) -> (f32, f32, f32) {
    let gate = p.distance(Vec2::new(0.0, 20.0));
    let altar = p.distance(Vec2::new(0.0, -14.0));
    let path = (wood::trail(p.y) - p.x).abs();
    let mut distance = path.min(gate - 1.1).min(altar - 5.6);
    // Shaded deer tracks connect the openings between the groves.
    for z in [-6.5, 6.5, 20.3, -20.3] {
        let detour = (p.y - z + 0.51 * (p.x * 0.52).sin()).abs() + 1.18;
        distance = distance.min(detour);
    }
    let margin = distance + (grain - 0.5) * 1.14;
    let stone = fade(6.39 - altar + (grain - 0.5) * 0.92).max(fade(3.1 - gate));
    let dirt = fade((2.62 - margin) * 0.69);
    let canopy = fade((p.x.abs() - 4.4) * 0.25);
    (stone, dirt, 1.0 - canopy * 0.51)
}

struct Sample {
    height: f32,
    // Interpolate weights in one opaque mesh so the edges blend without
    // transparent overlays crossing shadows, footprints or spell circles.
    weights: [f32; 4],
}

fn sample(p: Vec2, zone: Zone) -> Sample {
    let grain = noise(p * 1.22) * 0.64 + noise(p * 3.17) * 0.36;
    let broad = noise(p * 0.29);
    let (stone, soil, occlusion) = match zone {
        Zone::Town => town(p, grain),
        Zone::Forest => woods(p, grain),
    };
    let moisture = fade((noise(p * 0.54) * 0.5 + broad * 0.36 + grain * 0.14 - 0.43) * 3.2);
    let tint = occlusion * (0.66 + broad * 0.28 + grain * 0.06);
    let edge = p.abs().max_element();
    let rise = fade((edge - 31.0) / 13.0) * (1.3 + noise(p * 0.098) * 6.7);
    let height = rise - (1.0 - stone) * (0.002 + 0.013 * grain);
    Sample {
        height,
        weights: [stone, soil, tint, moisture],
    }
}

fn channel(p: Vec2) -> bool {
    p.x.abs() > 2.5 && p.y > -13.0 && p.y < -9.0
}

pub(super) fn mesh(zone: Zone) -> Mesh {
    // Stations include both exact banks and the two edges of the bridge.
    // The hills beyond the map can use a much coarser grid.
    let axis: Vec<_> = (-132_i32..=132)
        .map(|i| {
            let extra = (i.abs() - 116).max(0) * i.signum();
            i as f32 * 0.25 + extra as f32 * 2.25
        })
        .collect();
    let n = axis.len();
    let mut positions = Vec::with_capacity(n * n);
    let mut colors = Vec::with_capacity(n * n);
    let mut indices = Vec::with_capacity((n - 1) * (n - 1) * 6);
    for (row, &z) in axis.iter().enumerate() {
        for (col, &x) in axis.iter().enumerate() {
            let at = Vec2::new(x, z);
            let ground = sample(at, zone);
            positions.push([x, ground.height, z]);
            colors.push(ground.weights);
            if row + 1 == n || col + 1 == n {
                continue;
            }
            if zone == Zone::Town && channel((at + Vec2::new(axis[col + 1], axis[row + 1])) * 0.5) {
                continue;
            }
            let a = (row * n + col) as u32;
            let b = a + n as u32;
            indices.extend([a, b, b + 1, a, b + 1, a + 1]);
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
    fn streets_follow_the_server_bridge_and_the_ground_plane() {
        assert!(!channel(Vec2::new(2.5, -11.0)));
        assert!(channel(Vec2::new(-2.51, -11.0)));
        assert!(!channel(Vec2::new(9.0, -8.99)));
        assert!(sample(Vec2::new(0.0, -11.0), Zone::Town).weights[0] > 0.99);
        for x in -24..=24 {
            for z in -24..=24 {
                for zone in [Zone::Town, Zone::Forest] {
                    let s = sample(Vec2::new(x as f32, z as f32), zone);
                    assert!((-0.016..=0.0).contains(&s.height));
                    assert!(s.weights.iter().all(|w| (0.0..=1.0).contains(w)));
                }
            }
        }
    }
}
