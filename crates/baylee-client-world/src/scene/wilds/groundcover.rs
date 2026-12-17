//! A ring of independently culled outer sectors extends the original
//! landscape without moving a single planting in its centre.

use super::{
    Footprint, Painter, Patch, Scatter, Zone, blocked, frost, garden, gorge, terrain, wood,
};
use bevy::prelude::*;

pub(super) fn paint(draw: &mut Painter, zone: Zone, obstacles: &[Footprint], expanded: bool) {
    let mut core = Scatter(0x54f1_7be1);
    let mut outer = Scatter(0x0adc_11fc);
    let distance = if expanded {
        terrain::trail_distance
    } else {
        terrain::compact_distance
    };
    // Four original 14 m strips plus 24 m to either side.
    let edges = [-52., -28., -14., 0., 14., 28., 52.];
    for (x, &[left, right]) in edges.array_windows().enumerate() {
        for (z, &[back, front]) in edges.array_windows().enumerate() {
            let low = Vec2::new(left, back);
            let size = Vec2::new(right - left, front - back);
            let inner = (1..=4).contains(&x) && (1..=4).contains(&z);
            if !expanded && !inner {
                continue;
            }
            let seed = if inner { &mut core } else { &mut outer };
            let mut rng = Scatter(if inner {
                ((x - 1) * 4 + z - 1) as u32
            } else {
                (x * 6 + z + 74) as u32
            });
            let mut patch = Sector::default();
            let trials = if inner { 84 } else { 98 };
            for _ in 0..trials {
                let v = low + size * Vec2::new(seed.unit(), seed.unit());
                let margin = distance(zone, v);
                let p = Vec3::new(v.x, -0.007, v.y);
                if margin >= 1.75 && !blocked(p, obstacles) {
                    patch.plant(zone, p, margin, inner, &mut rng);
                }
            }
            if patch.grass {
                garden::bed(draw, patch.herbs, Vec3::ZERO);
            }
            if patch.stones {
                draw.detail(patch.pebbles, Vec3::ZERO);
            }
        }
    }
}

#[derive(Default)]
struct Sector {
    herbs: garden::Planting,
    pebbles: Patch,
    grass: bool,
    stones: bool,
}

impl Sector {
    fn plant(&mut self, zone: Zone, p: Vec3, margin: f32, inner: bool, rng: &mut Scatter) {
        let clump = rng.range(0.48, 1.06);
        match zone {
            Zone::Bloom | Zone::Summit => {
                super::super::highlands::understory(
                    &mut self.herbs,
                    &mut self.pebbles,
                    zone,
                    p,
                    clump,
                    rng,
                );
                self.grass = true;
                self.stones = true;
                return;
            }
            Zone::Frost => {
                if rng.unit() < 0.26 {
                    frost::drift(&mut self.pebbles, p, clump, rng);
                    self.stones = true;
                } else {
                    frost::heather(&mut self.herbs, p, clump, rng);
                    self.grass = true;
                }
                return;
            }
            Zone::Gorge => {
                if rng.unit() < 0.37 {
                    gorge::grit(&mut self.pebbles, p, clump, rng);
                    self.stones = true;
                } else {
                    gorge::yucca(&mut self.herbs, p, clump, rng);
                    self.grass = true;
                }
                return;
            }
            _ => {}
        }
        if zone == Zone::Ridge || rng.unit() < 0.21 {
            let extent = rng.range(0.04, 0.19);
            if inner {
                wood::slate(
                    &mut self.pebbles,
                    p,
                    Vec3::new(1.0, 0.54, 0.71) * extent,
                    rng,
                );
            } else {
                // Thin banks of clinker break up the road shoulders.
                self.pebbles
                    .bud(p, Vec3::new(1.4, 0.72, 0.81) * extent, 0x54_46_44);
            }
            self.stones = true;
            if zone == Zone::Ridge && rng.unit() < 0.67 {
                return;
            }
        }
        for _ in 0..if inner { 3 } else { 2 } {
            let delta = Vec3::new(rng.range(-0.4, 0.4), 0., rng.range(-0.4, 0.4));
            garden::tuft(&mut self.herbs, p + delta, clump, rng);
        }
        let roadside = zone == Zone::Meadow && margin < 4.;
        let chance = if roadside {
            0.18
        } else if inner {
            0.073
        } else {
            0.038
        };
        if zone != Zone::Ridge && rng.unit() < chance {
            let size = if zone == Zone::Meadow { 1.15 } else { 0.61 };
            garden::flowering_bush(&mut self.herbs, p, size * clump, rng);
        }
        self.grass = true;
    }
}
