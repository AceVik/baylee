//! All twelve cuts fit one rib cage. The same cross-sections also place
//! every stitch, stud and overlapping shell around the curved breast.
use super::{
    Avatar, Coat, Paint, Palette, Sculpt, Shoulders, leather, metal, outfit, robes, tailoring,
};
use bevy::prelude::*;

// Height above the hip pivot, half width and half depth, in centimetres.
const CUT: [[f32; 3]; 11] = [
    [-3., 16., 11.6],
    [6., 18., 13.],
    [13., 16., 12.],
    [19., 16.9, 12.4],
    [24., 18., 13.],
    [30., 20., 13.9],
    [35., 21.7, 14.2],
    [41., 22.9, 13.1],
    [45., 20.7, 11.9],
    [48., 14.8, 10.],
    [49.5, 9.4, 8.],
];

pub(super) fn surface(y: f32, angle: f32, relief: f32) -> Vec3 {
    let high = CUT
        .partition_point(|row| row[0] < y)
        .clamp(1, CUT.len() - 1);
    let [bottom, width, depth] = CUT[high - 1];
    let [top, wide, deep] = CUT[high];
    let weight = ((y - bottom) / (top - bottom)).clamp(0., 1.);
    let (side, front) = angle.sin_cos();
    vec3(
        (width + (wide - width) * weight + relief) * side,
        y,
        (depth + (deep - depth) * weight + relief) * front,
    )
}

/// Flat braid along a curved seam. Its two sides are separately projected
/// to the coat, so even a broad sash hugs the body under the armpit.
pub(super) fn braid(m: &mut Sculpt, dye: Paint, start: Vec2, end: Vec2, width: f32, relief: f32) {
    m.painted_panel(12, |t| {
        let centre = start.lerp(end, t);
        [1.0, -1.0].map(|side| {
            let point = surface(centre.y, centre.x + side * width, relief);
            (point, dye.tone(1.0 + side * 0.21))
        })
    });
}

pub(super) fn body(p: &Palette, avatar: Avatar) -> Sculpt {
    let mut m = Sculpt::default();
    let coat = avatar.costume.coat;
    outfit::neck(&mut m, p);
    let fabric = match coat {
        Coat::Linen => p.ivory,
        Coat::Astral => p.hem.mix(p.cloth, 0.39),
        Coat::Brigand | Coat::Ranger => p.leather.tone(0.82),
        Coat::Falconer => p.leather.mix(p.cloth, 0.52),
        Coat::Hide => p.leather.mix(p.ivory, 0.21),
        Coat::Mail | Coat::Scale | Coat::Sentinel | Coat::Cathedral => p.hem,
        Coat::Auto | Coat::Oracle | Coat::Pilgrim => p.cloth,
    };
    m.painted_rings(
        36,
        CUT.len(),
        -Vec3::Y * 3.,
        Vec3::Y * 49.5,
        fabric,
        |i, a| {
            let y = CUT[i][0];
            let wrinkle = (a * 11. + 0.45 * (y * 0.34).cos()).cos();
            let pull = (y * 0.67 + 2. * a.sin()).sin();
            let light = 0.85 + 0.32 * wrinkle + 0.15 * pull;
            (surface(y, a, 0.46 * wrinkle), fabric.tone(light))
        },
    );
    match coat {
        Coat::Auto => unreachable!("automatic coats use the profession's tunic"),
        Coat::Pilgrim | Coat::Linen | Coat::Oracle | Coat::Astral => robes::stitch(&mut m, p, coat),
        Coat::Ranger | Coat::Brigand | Coat::Falconer | Coat::Hide => leather::cut(&mut m, p, coat),
        Coat::Mail | Coat::Scale | Coat::Sentinel | Coat::Cathedral => {
            metal::forge(&mut m, p, coat);
        }
    }
    if !matches!(coat, Coat::Pilgrim | Coat::Oracle | Coat::Astral) {
        tailoring::belt(&mut m, p);
    }
    if !matches!(avatar.costume.shoulders, Shoulders::Scarf | Shoulders::Fur) {
        collar(&mut m, p, coat);
    }
    if let Some(item) = avatar.worn.charm {
        outfit::charm(&mut m, p, item);
    }
    m
}

fn collar(m: &mut Sculpt, p: &Palette, coat: Coat) {
    let (material, height) = match coat {
        Coat::Pilgrim => {
            tailoring::scarf(m, p, p.cloth.tone(0.73));
            return;
        }
        Coat::Linen => (p.ivory, 49.5),
        Coat::Oracle | Coat::Astral => (p.cloth, 54.),
        Coat::Mail | Coat::Scale | Coat::Sentinel | Coat::Cathedral => (p.steel, 52.),
        _ => (p.leather, 51.),
    };
    let rows = [
        (44.2, 19.7, 13.2, p.ink),
        (45.1, 19.5, 13.4, p.gold),
        (46., 19., 13., material),
        (48., 13., 10.9, material.tone(1.6)),
        (height - 0.8, 10.6, 9., material.tone(0.61)),
        (height, 10.7, 9.1, p.gold),
    ];
    m.painted_rings(
        24,
        rows.len(),
        Vec3::Y * 43.,
        Vec3::Y * height,
        material,
        |i, a| {
            let (y, width, depth, dye) = rows[i];
            let dip = a.cos().max(0.).powi(3) * 2.9;
            (
                vec3(width * a.sin(), y - dip, depth * a.cos()),
                dye.tone(1. + 0.25 * (6. * a).cos()),
            )
        },
    );
}

pub(super) fn sleeve(p: &Palette, coat: Coat) -> Sculpt {
    let mut m = Sculpt::default();
    let (fabric, elbow, puff) = match coat {
        Coat::Linen => (p.ivory, 7.5, 9.8),
        Coat::Oracle | Coat::Astral => (p.cloth, 11.3, 7.3),
        Coat::Brigand | Coat::Hide => (p.leather, 6.1, 7.3),
        Coat::Sentinel | Coat::Cathedral => (p.steel, 7.4, 8.7),
        Coat::Mail | Coat::Scale => (p.steel.tone(0.61), 7.2, 8.),
        _ => (p.cloth, 7.2, 7.5),
    };
    let rows = [
        (-26., elbow, p.ink),
        (-25.1, elbow + 0.4, p.gold),
        (-24., elbow, p.hem),
        (-21.6, elbow - 0.3, p.hem),
        (-21., elbow, p.gold),
        (-19., elbow - 0.5, fabric),
        (-15., puff, fabric),
        (-10., puff + 0.3, fabric),
        (-5., 7.5, fabric),
        (-1., 7., fabric),
        (2., 4.5, fabric),
    ];
    m.painted_rings(
        24,
        rows.len(),
        -Vec3::Y * 26.,
        Vec3::Y * 2.,
        fabric,
        |i, a| {
            let (y, width, dye) = rows[i];
            let ridge = (a * 7. + y * 0.14_f32).cos();
            let width = width + if i < 5 { 0. } else { 0.57 * ridge };
            (
                vec3(width * a.sin(), y, (width + 0.65) * a.cos()),
                dye.tone(0.97 + 0.43 * ridge),
            )
        },
    );
    m
}
