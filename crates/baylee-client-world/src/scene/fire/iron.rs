//! A hammered bronze basket with an openwork crown. A bracket fixes it
//! to the carved face of a pillar, or a foot carries it on its own.

use bevy::prelude::*;

use super::super::{Patch, Scatter, radial};

const IRON: u32 = 0x26_25_30;
const BRONZE: u32 = 0x77_44_2a;
const BRASS: u32 = 0xc3_86_48;
const GILT: u32 = 0xe7_b8_63;
const SLATE: u32 = 0x46_46_4d;

/// Origin is level with the coals. The light and flame meet at this point.
pub(super) fn basket(standing: bool) -> Mesh {
    let mut art = Patch::default();
    if standing {
        pedestal(&mut art);
    } else {
        bracket(&mut art);
    }

    art.stem(-Vec3::Y * 0.28, -Vec3::Y * 0.04, 0.09, 0.235, 12, IRON);
    art.column(-Vec3::Y * 0.27, 0.052, 0.124, 12, BRASS);
    art.column(-Vec3::Y * 0.096, 0.078, 0.241, 12, BRONZE);
    art.column(-Vec3::Y * 0.037, 0.027, 0.255, 12, BRASS);
    for i in 0..12 {
        let spoke = radial(i, 12);
        let start = spoke * 0.102 - Vec3::Y * 0.245;
        let seam = spoke * 0.217 - Vec3::Y * 0.095;
        art.stem(start, seam, 0.013, 0.021, 5, BRONZE);
        art.bud(spoke * 0.24 - Vec3::Y * 0.063, Vec3::splat(0.021), GILT);
        if i % 2 == 0 {
            let prong = spoke * 0.242;
            art.stem(seam, prong, 0.025, 0.03, 6, IRON);
            art.stem(prong, prong * 1.12 + Vec3::Y * 0.133, 0.028, 0.0, 6, BRASS);
        }
    }
    let mut seed = Scatter(0x040a_65ab);
    for i in 0..16 {
        let at = radial(i, 16) * 0.176;
        let coal = seed.pick(&[0x4a_25_23, 0x61_29_1f, 0x24_18_19, 0xc5_44_1a]);
        art.bud(at, Vec3::new(0.045, seed.range(0.027, 0.061), 0.054), coal);
    }
    art.mesh()
}

fn bracket(art: &mut Patch) {
    let back = Vec3::new(0.0, -0.37, -0.44);
    art.block(back, Vec3::new(0.198, 0.46, 0.136), IRON);
    art.block(back + Vec3::Z * 0.072, Vec3::new(0.14, 0.41, 0.03), BRONZE);
    for side in [-1.0, 1.0] {
        let bolt = back + Vec3::new(0.0, side * 0.164, 0.091);
        art.bud(bolt, Vec3::splat(0.028), GILT);
    }
    let socket = Vec3::Y * -0.278;
    art.stem(back, socket, 0.065, 0.054, 8, BRONZE);
    art.stem(back - Vec3::Y * 0.13, socket, 0.032, 0.046, 7, IRON);
    art.bud(socket, Vec3::new(0.091, 0.125, 0.091), BRONZE);
}

fn pedestal(art: &mut Patch) {
    for (bottom, top, lo, hi, color) in [
        (-1.02, -0.91, 0.328, 0.328, SLATE),
        (-0.91, -0.84, 0.31, 0.245, SLATE),
        (-0.84, -0.79, 0.244, 0.244, BRONZE),
        (-0.79, -0.73, 0.19, 0.14, BRASS),
        (-0.73, -0.46, 0.14, 0.118, IRON),
        (-0.46, -0.4, 0.146, 0.146, BRONZE),
        (-0.4, -0.28, 0.131, 0.09, BRASS),
    ] {
        art.stem(Vec3::Y * bottom, Vec3::Y * top, lo, hi, 8, color);
    }
    for i in 0..8 {
        let spoke = radial(i, 8);
        art.stem(
            spoke * 0.141 - Vec3::Y * 0.73,
            spoke * 0.121 - Vec3::Y * 0.46,
            0.017,
            0.012,
            5,
            BRONZE,
        );
    }
}
