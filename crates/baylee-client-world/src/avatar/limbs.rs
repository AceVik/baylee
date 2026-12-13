use baylee_world_protocol::NpcRole;
use bevy::prelude::*;

use super::Equipment;
use super::palette::Palette;
use super::sculpt::Sculpt;

pub(super) fn sleeve(p: &Palette, s: f32, role: Option<NpcRole>) -> Sculpt {
    let mut m = Sculpt::default();
    let armor = matches!(role, Some(NpcRole::Warden | NpcRole::Enemy));
    let sleeve = if armor { p.hem } else { p.ivory };
    m.profile(
        sleeve,
        &[
            [-26., 6.1, 6.1, 0.],
            [-23., 7.6, 8., 0.],
            [-11., 7.5, 8.8, 0.],
            [-6., 9., 10.1, 0.],
            [1., 9., 9.2, 0.],
            [5., 5., 6., 0.],
        ],
    );
    m.bead(p.hem, vec3(0., -23., 0.), vec3(7.7, 3.8, 8.7));
    m.profile(p.gold, &[[-23.2, 8., 9., 0.], [-21.8, 8., 9., 0.]]);
    // The mantle overlaps a small rounded pauldron.
    let plate = if armor {
        p.ink.mix(p.ivory, 0.31)
    } else {
        p.cloth
    };
    m.profile(
        plate,
        &[
            [-9., 10.8, 11., 0.],
            [-5., 11.4, 11.9, 0.],
            [0., 11., 11., 0.],
            [5., 8., 8., 0.],
            [7., 5.5, 5.5, 0.],
        ],
    );
    m.profile(p.gold, &[[-10., 11.4, 11.5, 0.], [-8., 11.6, 12.1, 0.]]);
    m.bead(p.gold, vec3(s * 10.77, -2.8, 0.), vec3(1., 2., 2.));
    if armor {
        m.profile(p.gold, &[[1., 10.9, 11., 0.], [2.5, 10., 10.3, 0.]]);
        m.bead(p.hem, vec3(0., 5., 0.), vec3(8.7, 5., 8.7));
    }
    m
}

pub(super) fn wrist(p: &Palette, s: f32, equipment: Equipment) -> Sculpt {
    let mut m = Sculpt::default();
    m.profile(
        p.leather,
        &[
            [-18., 5., 5.4, 0.],
            [-11., 6.1, 6.3, 0.],
            [-3., 7., 7.3, 0.],
            [2., 5., 5., 0.],
        ],
    );
    for y in [-16., -5.] {
        let w = if y < -10. { 6.3 } else { 7.4 };
        m.profile(
            p.leather.tone(1.7),
            &[[y - 1.6, w, w, 0.], [y + 1.6, w, w, 0.]],
        );
    }
    if equipment.band && s > 0. {
        m.profile(p.gold, &[[-16., 6.8, 6.8, 0.], [-10., 7.5, 7.5, 0.]]);
        m.bead(p.jewel, vec3(5.5, -13., 3.8), Vec3::splat(2.4));
    }
    m.oval(
        p.skin,
        vec3(0., -22., 1.),
        vec3(4.8, 7.6, 5.4),
        Quat::from_rotation_x(-0.15),
    );
    m.oval(
        p.skin.tone(0.94),
        vec3(-s * 2., -21.4, 5.3),
        vec3(2.2, 4.6, 2.1),
        Quat::from_rotation_x(-0.4),
    );
    if equipment.band && s > 0. {
        let thumb = vec3(-2., -21.4, 5.3);
        m.oval(
            p.gold,
            thumb,
            vec3(2.42, 0.98, 2.4),
            Quat::from_rotation_x(-0.4),
        );
        m.bead(p.jewel, thumb + Vec3::Z * 2.44, Vec3::splat(1.));
    }
    m
}

pub(super) fn trousers(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    m.profile(
        p.ink.mix(p.hem, 0.62),
        &[
            [-40., 7.6, 8.1, 0.],
            [-34., 8.7, 9., 0.],
            [-29., 9.3, 9.5, 0.],
            [-13., 9.5, 10.4, 0.],
            [-5., 9.1, 10.1, 0.],
            [3., 8.1, 8.3, 0.],
        ],
    );
    m
}

pub(super) fn gaiter(p: &Palette, s: f32, wear: Equipment) -> Sculpt {
    let mut m = Sculpt::default();
    let leather = if wear.boots { p.hem } else { p.leather };
    m.profile(
        leather,
        &[
            [-37., 7.1, 8.2, 0.],
            [-29., 6.8, 7.1, 0.],
            [-20., 8.2, 8.6, -1.],
            [-12., 9.3, 9.6, -1.],
            [-6., 8.9, 9.2, 0.],
            [1., 7.3, 8.1, 0.],
        ],
    );
    m.profile(
        leather.tone(1.43),
        &[
            [-13., 9.48, 10., -0.8],
            [-11., 10., 11., -0.3],
            [-5., 10.7, 11.3, 0.],
        ],
    );
    let trim = if wear.boots {
        p.gold
    } else {
        p.leather.tone(0.57)
    };
    m.profile(trim, &[[-7., 10.75, 11.4, 0.], [-4.8, 10.93, 11.54, 0.]]);
    m.bead(p.gold, vec3(s * 9.15, -10., 5.), Vec3::splat(1.5));
    m.profile(trim, &[[-30., 7.8, 8.3, 0.], [-27., 8.1, 8.5, 0.]]);
    if wear.boots {
        m.bead(p.jewel, vec3(0., -10., 10.5), vec3(2., 3.4, 1.3));
    }
    m
}

pub(super) fn shoe(p: &Palette, wear: Equipment) -> Sculpt {
    let mut m = Sculpt::default();
    let leather = if wear.boots { p.hem } else { p.leather };
    m.profile(
        p.ink,
        &[
            [-10., 8., 15.2, 6.],
            [-9., 9.4, 16., 6.],
            [-6.5, 9.5, 16., 6.],
        ],
    );
    m.profile(
        leather,
        &[
            [-7., 9.3, 15.8, 6.],
            [-4., 9.6, 16.3, 6.],
            [-1., 9., 15., 5.],
            [1.5, 8., 9.5, 1.],
            [5., 7.2, 8., 0.],
        ],
    );
    m.profile(
        leather.tone(1.38),
        &[[-8., 9.6, 16.4, 6.], [-6.6, 9.6, 16.32, 6.]],
    );
    if wear.boots {
        m.bead(p.gold, vec3(0., -3., 18.), vec3(6., 3.2, 4.6));
    }
    m
}
