//! Both inns use the names and emblems the people on the quay talk about.
//! Relief stays in the facade mesh and follows its occlusion.
use super::{BRONZE, GOLD, INK, IVORY, Patch, TIMBER};
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub(super) enum Inn {
    BlueCup,
    TwoAnchors,
}

impl Inn {
    pub(super) fn hang(self, art: &mut Patch, at: Vec3) {
        for s in [-1., 1.] {
            let beam = at + Vec3::new(s * 0.44, 0.68, 0.19);
            art.block(beam, Vec3::new(0.083, 0.12, 0.91), TIMBER);
            art.column(
                beam + Vec3::Z * 0.315 - Vec3::Y * 0.26,
                0.22,
                0.036,
                7,
                BRONZE,
            );
        }
        let board = at + Vec3::Z * 0.5;
        art.block(board, Vec3::new(1.48, 0.90, 0.116), GOLD);
        art.block(board + Vec3::Z * 0.06, Vec3::new(1.386, 0.805, 0.065), INK);
        let relief = board + Vec3::Z * 0.17;
        match self {
            Self::BlueCup => {
                let blue = 0x5b_b6_f7;
                art.stem(
                    relief - Vec3::Y * 0.18,
                    relief + Vec3::Y * 0.221,
                    0.217,
                    0.319,
                    18,
                    blue,
                );
                art.column(relief + Vec3::Y * 0.219, 0.041, 0.326, 18, IVORY);
                art.column(relief - Vec3::Y * 0.226, 0.051, 0.38, 16, GOLD);
                for i in 0..10 {
                    let point = |k: i32| {
                        let (s, c) = (std::f32::consts::PI * k as f32 * 0.1).sin_cos();
                        relief + Vec3::new(0.274 + s * 0.19, 0.045 + c * 0.139, 0.)
                    };
                    art.stem(point(i), point(i + 1), 0.032, 0.032, 6, blue);
                }
            }
            Self::TwoAnchors => {
                for s in [-1., 1.] {
                    let p = relief + Vec3::X * s * 0.323;
                    art.column(p - Vec3::Y * 0.27, 0.53, 0.041, 7, IVORY);
                    art.bud(p + Vec3::Y * 0.267, Vec3::splat(0.084), GOLD);
                    art.block(p + Vec3::Y * 0.114, Vec3::new(0.34, 0.058, 0.066), IVORY);
                    for side in [-1., 1.] {
                        let tip = p + Vec3::new(side * 0.201, -0.146, 0.);
                        art.stem(p - Vec3::Y * 0.27, tip, 0.033, 0.044, 6, IVORY);
                        art.tri(
                            tip - Vec3::X * 0.08,
                            tip + Vec3::X * 0.08,
                            tip + Vec3::Y * 0.15,
                            GOLD,
                        );
                    }
                }
            }
        }
    }
}
