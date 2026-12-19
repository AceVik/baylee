//! Offline art preview. No rules, host messages, random draws or automatic
//! upkeep triggers. This module (including the assets) is absent from shipping.
mod material;
mod model;
mod motion;
mod ribbon;
#[cfg(test)]
mod tests;

use crate::{
    Duel, DuelPhase, DuelSet, InstalledHost, host::LinkState, prefs::Prefs, sound::Effects, table,
    ui_button::Clicks,
};
use bevy::{asset::embedded_asset, prelude::*, window::PrimaryWindow};
use material::Resin;
use model::Face;

// Normalised radius of the polished tips, shared with the roll support function.
const BEVEL: f32 = 0.052;
const HOLD: f32 = 4.;
const EXIT: f32 = 0.22;
const IVORY: Color = Color::srgb_u8(253, 246, 218);
const ONYX: Color = Color::srgb_u8(19, 27, 40);

pub(super) fn install(app: &mut App) {
    if !std::env::var("BAYLEE_PREVIEW_DICE").is_ok_and(|s| s == "1") {
        return;
    }
    embedded_asset!(app, "upkeep_dice/resin.wesl");
    app.add_plugins(MaterialPlugin::<Resin>::default())
        .add_systems(Startup, prepare)
        .add_systems(OnEnter(DuelPhase::Playing), open)
        .add_systems(OnExit(DuelPhase::Playing), |mut commands: Commands| {
            commands.remove_resource::<Preview>();
        })
        .add_systems(
            Update,
            (advance, ribbon::sync, sync_scene, glide)
                .chain()
                .in_set(DuelSet::Present)
                .after(table::apply_camera_rig)
                .after(table::sync_scene)
                .run_if(in_state(DuelPhase::Playing))
                .run_if(resource_exists::<Preview>),
        );
}

#[derive(Resource)]
struct Kit {
    shell: Handle<Mesh>,
    ground: Handle<Mesh>,
    font: Handle<Font>,
    skins: [Handle<Resin>; 2],
    shadows: [Handle<Resin>; 2],
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Resin>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    let marks = images.add(material::engraving());
    let finishes = [
        Resin::polished(&marks, IVORY, ONYX),
        Resin::polished(&marks, ONYX, IVORY),
    ];
    commands.insert_resource(Kit {
        shell: meshes.add(model::die()),
        ground: meshes.add(
            Mesh::from(Rectangle::new(1., 1.))
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![Vec2::NEG_ONE; 4]),
        ),
        font: fonts.add(Font::from_bytes(material::FONT.to_vec())),
        shadows: finishes.each_ref().map(|m| materials.add(m.shadow())),
        skins: finishes.map(|m| materials.add(m)),
    });
}

#[derive(Component)]
struct Piece {
    side: usize,
    shadow: bool,
}

// Already sampled at the presentation clock, unlike an exponentially smoothed
// card goal. Interpolating a second time would delay contact relative to sound.
#[derive(Component)]
struct Sampled(table::Motion);

#[derive(Resource, Default)]
struct Preview {
    variant: u32,
    roll: Option<Roll>,
}

#[derive(Clone, Copy)]
struct Roll {
    faces: [Face; 2],
    variant: u32,
    seconds: f32,
}

impl Roll {
    // All eight faces per finish in eight button presses. The future mode
    // supplies these two values from a validated game event instead.
    fn demo(variant: u32) -> Self {
        const PAIRS: [[Face; 2]; 8] = {
            use Face::{Beast, Bolt, Cage, Eye, Grave, Life, Scry, Warrior};
            [
                [Scry, Bolt],
                [Grave, Life],
                [Eye, Cage],
                [Warrior, Beast],
                [Bolt, Scry],
                [Life, Grave],
                [Cage, Eye],
                [Beast, Warrior],
            ]
        };
        Self {
            faces: PAIRS[variant as usize % 8],
            variant,
            seconds: 0.,
        }
    }

    fn rolling(self) -> bool {
        self.seconds < motion::DURATION
    }

    fn step(&mut self, delta: f32, reduced: bool, mut hit: impl FnMut(usize, usize)) {
        let previous = self.seconds;
        if reduced && self.rolling() {
            self.seconds = motion::DURATION;
            hit(0, 4);
            return;
        }
        self.seconds += delta;
        if previous >= motion::DURATION {
            return;
        }
        for side in 0..2 {
            // A frame hitch must not dump a backlog of taps into the mixer.
            let times = motion::impacts(side, self.variant);
            if let Some(step) = times
                .iter()
                .rposition(|&t| previous < t && t <= self.seconds && self.seconds - t < 0.125)
            {
                hit(side, step);
            }
        }
    }

    fn scale(self, reduced: bool) -> f32 {
        if reduced {
            return 1.;
        }
        let t = (self.seconds / 0.115)
            .min((motion::DURATION + HOLD + EXIT - self.seconds) / EXIT)
            .clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
}

fn open(mut commands: Commands, kit: Res<Kit>, duel: Res<Duel>, host: Option<Res<InstalledHost>>) {
    if duel.replay.is_some()
        || duel.watching
        || !host.is_some_and(|h| matches!(h.0.link(), LinkState::Local))
    {
        return;
    }
    commands.insert_resource(Preview::default());
    for side in 0..2 {
        for shadow in [false, true] {
            let (mesh, material) = if shadow {
                (&kit.ground, &kit.shadows[side])
            } else {
                (&kit.shell, &kit.skins[side])
            };
            commands.spawn((
                Piece { side, shadow },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Sampled(table::Motion {
                    target: Transform::IDENTITY,
                }),
                Visibility::Hidden,
                Pickable::IGNORE,
                DespawnOnExit(DuelPhase::Playing),
            ));
        }
    }
}

fn advance(
    mut state: ResMut<Preview>,
    time: Res<Time>,
    prefs: Res<Prefs>,
    mut clicks: Clicks<ribbon::Throw>,
    mut effects: Effects,
) {
    if !clicks.read().is_empty() && !state.roll.is_some_and(Roll::rolling) {
        state.roll = Some(Roll::demo(state.variant));
        state.variant = state.variant.wrapping_add(1);
    }
    if state.roll.is_none() {
        return;
    }
    if let Some(roll) = &mut state.roll {
        let speed = if roll.rolling() {
            prefs.all().motion_speed.factor()
        } else {
            1.
        };
        roll.step(
            time.delta_secs() * speed,
            prefs.all().reduce_motion,
            |side, step| effects.die_contact(step, side == 1),
        );
        if roll.seconds >= motion::DURATION + HOLD + EXIT {
            state.roll = None;
        }
    }
}

fn sync_scene(
    state: Res<Preview>,
    shown: Res<table::ShownRig>,
    prefs: Res<Prefs>,
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    kit: Res<Kit>,
    mut materials: ResMut<Assets<Resin>>,
    mut pieces: Query<(&Piece, &mut Sampled, &mut Visibility)>,
) {
    if !state.is_changed() && !shown.is_changed() && !window.is_changed() {
        return;
    }
    let size = window.size();
    let stage = shown.rig().and_then(|rig| {
        let lens = table::Lens::new(rig, size);
        let at = size * Vec2::new(0.5, 0.445);
        let plane = table::CARD_LIFT + 0.035;
        let origin = lens.on_plane(at, plane)?;
        let radius = origin
            .distance(lens.on_plane(at + Vec2::X * (size.y * 0.095).min(size.x * 0.077), plane)?);
        Some((origin, radius, Quat::from_rotation_y(rig.yaw)))
    });
    let (Some(roll), Some((origin, radius, heading))) = (state.roll, stage) else {
        for (_, _, mut visibility) in &mut pieces {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let reduced = prefs.all().reduce_motion;
    let scale = roll.scale(reduced);
    let mut poses = [[Transform::IDENTITY; 2]; 2];
    for (side, pair) in poses.iter_mut().enumerate() {
        let sign = if side == 0 { -1. } else { 1. };
        let target = Quat::from_rotation_y(sign * 0.095) * roll.faces[side].seated();
        let pose = motion::sample(side, roll.variant, target, roll.seconds);
        let point =
            origin + heading * (pose.position.with_y(0.) + Vec3::X * (sign * 1.525)) * radius;
        let height = (pose.position.y - (BEVEL + (1. - BEVEL) / 3.0_f32.sqrt())).max(0.);
        let pulse = if reduced {
            0.
        } else {
            ((roll.seconds - motion::impacts(side, roll.variant)[3]) / 0.54).clamp(0., 1.)
        };
        if let Some(mut mat) = materials.get_mut(&kit.shadows[side]) {
            mat.ground(height, pulse, scale);
        }
        pair[0] = Transform::from_translation(point + Vec3::Y * (pose.position.y * radius * scale))
            .with_rotation(heading * pose.rotation)
            .with_scale(Vec3::splat((radius * scale).max(0.0001)));
        pair[1] = Transform::from_translation(
            point + heading * Vec3::new(0.12, 0., 0.09) * radius * (1. + height),
        )
        .with_rotation(heading * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
        .with_scale(Vec3::splat(radius * (4.4 + height * 0.38)));
    }
    for (piece, mut sampled, mut visibility) in &mut pieces {
        let target = poses[piece.side][usize::from(piece.shadow)];
        if sampled.0.target != target {
            sampled.0.target = target;
        }
        visibility.set_if_neq(Visibility::Inherited);
    }
}

fn glide(mut pieces: Query<(&Sampled, &mut Transform), Changed<Sampled>>) {
    for (sample, mut transform) in &mut pieces {
        transform.set_if_neq(sample.0.target);
    }
}
