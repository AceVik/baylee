//! Sparse road rasterization and verge placement.
mod atlas;
pub use atlas::map_roads;
use baylee_world_protocol::Zone;
use bevy::prelude::*;

struct Leg {
    start: Vec2,
    end: Vec2,
    unit: Vec2,
    length: f32,
}

impl Leg {
    fn distance_squared(&self, p: Vec2) -> f32 {
        let local = p - self.start;
        let t = local.dot(self.unit).clamp(0., self.length);
        (local - self.unit * t).length_squared()
    }
}

fn legs(zone: Zone) -> &'static [Leg] {
    // Plantings sample this thousands of times. Normalize each segment once.
    use std::sync::LazyLock;
    static ROADS: LazyLock<[Vec<Leg>; Zone::ALL.len()]> = LazyLock::new(|| Zone::ALL.map(build));
    &ROADS[zone as usize]
}

fn build(zone: Zone) -> Vec<Leg> {
    let point = |(x, z)| Vec2::new(f32::from(x), f32::from(z)) * 0.1;
    map_roads(zone)
        .iter()
        .flat_map(|line| line.windows(2))
        .map(move |endpoints| {
            let start = point(endpoints[0]);
            let end = point(endpoints[1]);
            let length = start.distance(end);
            Leg {
                start,
                end,
                unit: (end - start) / length,
                length,
            }
        })
        .collect()
}

/// Metres to the nearest centreline for verge plantings.
pub(in crate::scene) fn trail_distance(zone: Zone, p: Vec2) -> f32 {
    legs(zone)
        .iter()
        .map(|leg| leg.distance_squared(p))
        .fold(f32::INFINITY, f32::min)
        .sqrt()
}

/// Rasterize only the strips that can actually change the ground weights.
/// Padding covers the widest shoulder plus grain displacement. Compute the
/// square root once per station even where several routes meet.
pub(super) fn raster(zone: Zone, axis: &[f32]) -> Vec<f32> {
    let mut field = vec![f32::INFINITY; axis.len() * axis.len()];
    let span = |a: f32, b: f32| {
        let lo = axis.partition_point(|&v| v < a.min(b) - 3.5);
        let hi = axis.partition_point(|&v| v <= a.max(b) + 3.5);
        lo..hi
    };
    for leg in legs(zone) {
        let row = span(leg.start.x, leg.end.x);
        for z in span(leg.start.y, leg.end.y) {
            for x in row.clone() {
                let w = &mut field[z * axis.len() + x];
                *w = w.min(leg.distance_squared(Vec2::new(axis[x], axis[z])));
            }
        }
    }
    for w in &mut field {
        *w = w.sqrt();
    }
    field
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::Point;

    #[test]
    fn painted_centrelines_are_clear_of_obstacles_in_the_shipped_world() {
        let world = baylee_world_engine::World::builtin().unwrap();
        let point = |(x, z)| Point { x, z };
        for zone in Zone::ALL.into_iter().filter(|z| z.is_wilderness()) {
            for &line in map_roads(zone) {
                assert!(line.len() > 1);
                for pair in line.windows(2) {
                    let (a, b) = (point(pair[0]), point(pair[1]));
                    assert_ne!(a, b);
                    for &obstacle in &world.zone(zone).obstacles {
                        assert!(
                            !obstacle.blocks(a, b, 5),
                            "{zone:?} {a:?}–{b:?} crosses {obstacle:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn raster_and_foliage_agree_through_the_full_painted_width() {
        let axis: Vec<_> = (-32_i16..=32).map(|i| f32::from(i) * 1.5).collect();
        for zone in Zone::ALL.into_iter().filter(|z| z.is_wilderness()) {
            let field = raster(zone, &axis);
            for (i, d) in field.into_iter().enumerate() {
                let p = Vec2::new(axis[i % axis.len()], axis[i / axis.len()]);
                let exact = trail_distance(zone, p);
                assert!((d.min(3.2) - exact.min(3.2)).abs() < 0.0001);
            }
        }
    }
}
