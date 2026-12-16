//! Segmented copper cupolas, hipped tile roofs and the guild's rotating atlas.
use super::{
    BRONZE, CLAY, COPPER, Drift, GOLD, INK, IRON, IVORY, Painter, Patch, RUBY, TEAL, TIMBER, fire,
    radial,
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Crown {
    Hip,
    Lantern,
    Atlas,
    Dome,
    Belfry,
}

impl Crown {
    pub(super) fn rise(self) -> f32 {
        match self {
            Self::Hip => 2.25,
            Self::Lantern => 3.7,
            Self::Atlas => 4.65,
            Self::Dome => 5.2,
            Self::Belfry => 6.45,
        }
    }

    pub(super) fn paint(self, art: &mut Patch, size: Vec2, top: f32, crest: u32, detail: bool) {
        let base = top * Vec3::Y;
        let roof = match crest {
            RUBY => CLAY,
            INK => 0x32_48_66,
            TEAL => 0x20_69_72,
            _ => 0x46_7c_73,
        };
        let height = if self == Self::Hip { 1.99 } else { 0.9 };
        let last = if self == Self::Hip {
            Vec2::new(0.65, 0.12)
        } else {
            Vec2::splat(1.48)
        };
        let half = size * 0.5 + Vec2::splat(0.21);
        art.block(
            base + Vec3::Y * 0.058,
            Vec3::new(half.x * 2., 0.116, half.y * 2.),
            IRON,
        );
        let bands = if detail { 7 } else { 1 };
        for face in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
            let axis = Vec3::Y.cross(face);
            let section = |t: f32, width: f32| {
                let edge = half.lerp(last, t);
                let pitch = t * t * 0.23 + t * 0.77;
                base + Vec3::Y * (0.117 + height * pitch)
                    + face * face.xz().abs().dot(edge)
                    + axis * (axis.xz().abs().dot(edge) * width)
            };
            for i in 0..bands {
                let lo = i as f32 / bands as f32;
                let hi = (i + 1) as f32 / bands as f32;
                let lip = Vec3::Y * if detail { 0.037 } else { 0. };
                let a = section(lo, -1.);
                let b = section(lo, 1.);
                art.quad(a, b, b + lip, a + lip, IRON);
                art.quad(a + lip, b + lip, section(hi, 1.), section(hi, -1.), roof);
            }
            if detail {
                art.stem(section(0., -1.), section(0., 1.), 0.04, 0.04, 5, COPPER);
                art.stem(section(0., -1.), section(1., -1.), 0.102, 0.084, 6, BRONZE);
                for i in -3..=3 {
                    let k = i as f32 * 0.25;
                    for j in 0..2 {
                        let lo = j as f32 * 0.5;
                        let start = section(lo, k) + Vec3::Y * 0.031;
                        let end = section(lo + 0.5, k) + Vec3::Y * 0.031;
                        art.stem(start, end, 0.025, 0.017, 4, INK);
                    }
                }
            }
        }
        let at = base + Vec3::Y * (0.117 + height);
        art.block(at, Vec3::new(last.x * 2.08, 0.138, last.y * 2.08), BRONZE);
        match self {
            Self::Hip => {
                let chimney = base + Vec3::new(1.61, 1.10, -0.65);
                art.block(chimney, Vec3::new(0.48, 1.88, 0.45), TIMBER);
                art.block(
                    chimney + Vec3::Y * 0.94,
                    Vec3::new(0.59, 0.116, 0.56),
                    COPPER,
                );
            }
            Self::Dome => dome(art, at, 2.52, roof, detail),
            Self::Lantern => dome(art, at, 1.52, roof, detail),
            Self::Atlas => {
                art.stem(at, at + Vec3::Y * 0.83, 1.4, 0.6, 12, INK);
                art.column(at + Vec3::Y * 0.805, 0.11, 0.78, 12, GOLD);
            }
            Self::Belfry => belfry(art, at, roof, detail),
        }
    }
}

fn dome(art: &mut Patch, at: Vec3, radius: f32, roof: u32, detail: bool) {
    let n = if detail { 32 } else { 16 };
    art.column(at, 0.34, radius * 0.91, n, INK);
    art.column(at + Vec3::Y * 0.34, 0.093, radius * 1.03, n, GOLD);
    let rim = at + Vec3::Y * 0.433;
    let levels = if detail { 8 } else { 4 };
    let point = |dir: Vec3, i| {
        let (s, c) = (FRAC_PI_2 * i as f32 / levels as f32).sin_cos();
        rim + (dir * c + Vec3::Y * s) * radius
    };
    for side in 0..n {
        let a = radial(side, n);
        let b = radial((side + 1) % n, n);
        for i in 0..levels {
            let start = point(a, i);
            let end = point(a, i + 1);
            art.quad(start, point(b, i), point(b, i + 1), end, roof);
            if detail && side % 4 == 0 {
                art.stem(start, end, 0.052, 0.052, 5, COPPER);
            }
        }
    }
    let peak = rim + Vec3::Y * radius;
    art.stem(
        peak - Vec3::Y * 0.09,
        peak + Vec3::Y * 0.49,
        0.26,
        0.08,
        8,
        BRONZE,
    );
    art.bud(peak + Vec3::Y * 0.536, Vec3::new(0.178, 0.27, 0.178), GOLD);
}

fn belfry(art: &mut Patch, at: Vec3, roof: u32, detail: bool) {
    art.block(at + Vec3::Y * 0.68, Vec3::new(2.16, 1.36, 2.16), IVORY);
    art.block(at + Vec3::Y * 1.35, Vec3::new(2.36, 0.13, 2.36), BRONZE);
    for x in [-0.95, 0.95] {
        for z in [-0.95, 0.95] {
            art.column(at + Vec3::new(x, 1.41, z), 1.2, 0.139, 8, TIMBER);
        }
    }
    art.stem(
        at + Vec3::Y * 1.61,
        at + Vec3::Y * 2.56,
        0.56,
        0.29,
        12,
        COPPER,
    );
    art.bud(at + Vec3::Y * 1.57, Vec3::splat(0.12), GOLD);
    art.block(at + Vec3::Y * 2.66, Vec3::new(2.72, 0.16, 2.72), BRONZE);
    art.stem(at + Vec3::Y * 2.7, at + Vec3::Y * 5.11, 1.51, 0.1, 8, roof);
    art.bud(at + Vec3::Y * 5.09, Vec3::splat(0.17), GOLD);
    if detail {
        for normal in [Vec3::X, Vec3::Z] {
            let hub = at + Vec3::Y * 0.7 + normal * 1.09;
            let dial = hub + normal * 0.059;
            art.stem(hub, dial, 0.53, 0.51, 24, GOLD);
            art.stem(dial, dial + normal * 0.02, 0.47, 0.47, 24, INK);
            let pin = dial + normal * 0.036;
            let right = Vec3::Y.cross(normal);
            for i in 0..12 {
                let v = radial(i, 12);
                art.bud(
                    pin + 0.4 * (right * v.x + Vec3::Y * v.z),
                    Vec3::splat(0.033),
                    IVORY,
                );
            }
            art.stem(
                pin,
                pin + right * 0.21 + Vec3::Y * 0.12,
                0.043,
                0.018,
                5,
                GOLD,
            );
            art.stem(
                pin,
                pin - right * 0.26 + Vec3::Y * 0.188,
                0.043,
                0.018,
                5,
                GOLD,
            );
        }
    }
}

pub(super) fn orrery(draw: &mut Painter, owner: Entity, origin: Vec3) {
    let mut art = Patch::default();
    art.bud(Vec3::ZERO, Vec3::splat(0.5), 0x6a_d3_d5);
    for (radius, tilt, paint) in [(0.8, 0.39, GOLD), (1.1, 1.01, COPPER), (1.32, -0.7, GOLD)] {
        let point = |i| Quat::from_rotation_x(tilt) * radial(i, 36) * radius;
        for i in 0..36 {
            art.stem(point(i), point(i + 1), 0.039, 0.039, 5, paint);
        }
        art.bud(point(17), Vec3::splat(0.132), IVORY);
    }
    let id = draw.detail(art, origin);
    draw.commands.entity(id).insert((
        fire::Mount(owner),
        Drift {
            origin,
            speed: 0.31,
            swing: Vec3::Y * 0.05,
            spin: 1.,
        },
    ));
}
