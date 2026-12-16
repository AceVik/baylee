//! All transforms are absolute in the actor's local space. The upper body
//! leads a stride at the hips and counters it at the shoulders. Clothes,
//! wrist and head pivots are positioned from their parent bones.

use baylee_world_protocol::{Appearance, Gender, NpcRole, NpcSpecies, People};
use bevy::prelude::*;

use super::gait::Gait;
use super::{Avatar, SIDES, lineage};
use crate::ActorMotion;

#[derive(Clone, Copy)]
pub(super) enum Joint {
    Body,
    Hem,
    Head,
    Locks(usize),
    Eyes,
    Mantle,
    Tail,
    Wing(usize),
    Sleeve(usize),
    Wrist(usize),
    Thigh(usize),
    Shin(usize),
    Shoe(usize),
}

#[derive(Clone, Copy)]
pub(super) struct Build {
    pub bone: f32,
    pub torso: Vec3,
    pub hips: f32,
    pub limb: Vec3,
    /// Additional taper at the belt, shared by the coat and hanging cloth.
    pub waist: f32,
    /// Extra space for fingers around a full lower torso.
    spread: f32,
    head: Vec3,
}

impl From<Appearance> for Build {
    fn from(look: Appearance) -> Self {
        // Scale the neck, limbs and skull independently. In particular a
        // dwarf has shorter legs, broader ribs and a full-sized skull.
        let (bone, width, body, arm, head) = match look.people {
            People::Vampire => (0.445, 0.895, 1.15, 1.25, vec3(0.42, 0.535, 0.49)),
            People::Human => (0.425, 0.94, 1.14, 1.22, vec3(0.422, 0.532, 0.49)),
            People::Catfolk => (0.419, 0.9, 1.11, 1.2, vec3(0.47, 0.53, 0.53)),
            People::Elf => (0.455, 0.85, 1.175, 1.28, vec3(0.407, 0.554, 0.49)),
            People::Dwarf => (0.322, 1.16, 0.988, 1.05, vec3(0.49, 0.538, 0.53)),
            People::Foxfolk => (0.413, 0.87, 1.095, 1.18, vec3(0.457, 0.529, 0.51)),
            People::Riverfolk => (0.459, 0.834, 1.181, 1.29, vec3(0.416, 0.539, 0.49)),
            People::Stoneborn => (0.453, 1.073, 1.188, 1.28, vec3(0.461, 0.54, 0.51)),
        };
        let (shoulder, hips, jaw, muscle) = match look.gender {
            Gender::Masculine | Gender::Legacy => (1.09, 0.96, 1.055, 1.06),
            Gender::Feminine => (0.94, 1.09, 0.964, 0.94),
        };
        let (breadth, girth, height) = match look.physique {
            1 => (0.865, 0.84, 1.024),
            2 => (1.16, 1.21, 0.985),
            _ => (1., 1., 1.),
        };
        // Fullness is independent of the skeletal preset. Most of the
        // volume sits around the belt and the lower ribs. Preserve bone
        // lengths, with a much smaller change at the cheeks and temples.
        let fullness =
            (f32::from(look.fullness) / f32::from(Appearance::MAX_FULLNESS)).clamp(-1., 1.);
        let fill = fullness * (0.83 + 0.17 * fullness);
        let limb = width * muscle * girth * (1. + 0.235 * fill);
        Self {
            bone: bone * height,
            torso: vec3(
                width * breadth * shoulder * (1. + 0.21 * fill),
                body,
                (0.88 * width + 0.06) * girth * (1. + 0.265 * fill),
            ),
            hips: width * breadth * hips * (1. + 0.34 * fill),
            limb: vec3(limb * 0.85, arm, limb * 0.91),
            waist: 1. + 0.19 * fill,
            spread: fill.max(0.),
            head: head
                * vec3(
                    jaw * (0.79 + 0.21 * breadth) * (1. + 0.066 * fill),
                    1.,
                    1. + 0.04 * fill,
                ),
        }
    }
}

impl Build {
    /// Keep a thick glove clear of the lower ribs. A wider hip needs more
    /// space than a broad shoulder. Add a little rotation at the shoulder
    /// and cancel it at the elbow so the forearm still hangs vertically.
    fn arm_room(self) -> f32 {
        let room = 0.198 * self.hips + 0.075 * self.limb.x - 0.218 * self.torso.x;
        (room / (0.246 * self.limb.y) - 0.16 + 0.056 * self.spread).clamp(0., 0.31)
    }

    /// Differences in limb length and chest depth apply on top of the selected
    /// physique. A broader back moves the upper arms with the shoulder seams.
    pub(super) fn for_avatar(avatar: Avatar) -> Self {
        use NpcSpecies::{
            Angel, Base, Boar, Demon, Drake, Dryad, Fox, Goblin, Hare, Hawk, Lizard, Minotaur,
            Ogre, Orc, Owl, Raven, Satyr, Stag, Troll, Wolf,
        };
        let mut build = Self::from(avatar.appearance);
        // Legs, shoulder span, spine, arm length, skull.
        let (legs, span, spine, arm, skull) = match avatar.costume.species {
            Base => return build,
            Orc => (1.05, 1.26, 1.1, 1.11, 1.14),
            Goblin => (0.66, 0.79, 0.72, 0.87, 1.13),
            Troll => (1.19, 1.17, 1.14, 1.36, 1.18),
            Ogre => (1.1, 1.48, 1.26, 1.23, 1.3),
            Angel => (1.14, 1.01, 1.1, 1.08, 1.03),
            Demon => (1.12, 1.13, 1.09, 1.1, 1.06),
            Raven => (0.99, 0.9, 0.94, 1.02, 1.04),
            Owl => (0.85, 1.01, 0.92, 0.89, 1.23),
            Hawk => (1.08, 0.95, 1., 1.06, 1.1),
            Lizard => (0.95, 0.91, 0.94, 1.04, 1.04),
            Drake => (1.09, 1.15, 1.11, 1.12, 1.17),
            Wolf => (1.03, 1.07, 1.04, 1.06, 1.1),
            Fox => (0.93, 0.88, 0.9, 0.96, 1.07),
            Minotaur => (1.17, 1.39, 1.17, 1.19, 1.31),
            Stag => (1.13, 0.93, 1.05, 1.1, 1.09),
            Hare => (0.8, 0.78, 0.81, 0.86, 1.04),
            Boar => (0.88, 1.24, 1.01, 0.98, 1.23),
            Satyr => (0.96, 1.03, 0.94, 0.99, 1.04),
            Dryad => (1.09, 0.86, 1.08, 1.05, 1.01),
        };
        build.bone *= legs;
        build.torso *= vec3(span, spine, 0.87 * span + 0.13);
        build.hips *= 0.68 * span + 0.32;
        build.limb *= vec3(span, arm, span);
        build.head *= skull;
        build
    }
}

struct Arm {
    sleeve: Transform,
    wrist: Transform,
}

impl Arm {
    /// Delay the forearm behind the shoulder as the opposite knee drives
    /// forward. At rest the thumb faces forward, with the palm turned inward
    /// towards the thigh. Keep the elbow attachment fixed through every bend.
    fn pair(
        body: Transform,
        build: Build,
        gait: &Gait,
        gesture: &Gesture,
        breath: f32,
    ) -> [Self; 2] {
        let extra = build.arm_room();
        let run = gait.run;
        SIDES.map(|side| {
            let drive = side * (0.96 * gait.lead + 0.18 * gait.sway);
            let follow = side * (0.81 * gait.lead + 0.42 * gait.sway);
            let (raise, spread, bend, turn) = gesture.arm(side);
            let swing = 0.104 + 0.19 * run + drive * (0.34 + 0.31 * run) - raise;
            let elbow =
                -0.256 - 0.21 * gait.stride - 0.69 * run + 0.17 * follow - bend - 0.024 * breath;
            let elevation = 0.184 + 0.016 * breath + 0.031 * drive.abs() + spread + extra;
            let shoulder = vec3(
                side * 0.218,
                0.402 + 0.004 * breath + 0.005 * drive,
                -0.008 * drive,
            );
            let sleeve = Transform::from_translation(body.transform_point(shoulder))
                .with_rotation(
                    body.rotation
                        * Quat::from_rotation_y(side * (turn + 0.093 * drive))
                        * Quat::from_rotation_z(side * elevation)
                        * Quat::from_rotation_x(swing),
                )
                .with_scale(build.limb);
            let roll = -0.27 - 0.13 * run + 0.15 * follow + 0.035 * breath;
            let wrist = Transform::from_translation(sleeve.transform_point(vec3(0., -0.246, 0.)))
                .with_rotation(
                    sleeve.rotation
                        * Quat::from_rotation_x(elbow)
                        * Quat::from_rotation_z(-side * (0.163 + 0.088 * run + extra))
                        * Quat::from_rotation_y(side * roll),
                )
                .with_scale(build.limb);
            Self { sleeve, wrist }
        })
    }
}

pub(super) struct Pose {
    stature: f32,
    body: Transform,
    hem: Transform,
    head: Transform,
    pub(super) locks: super::hair::Locks,
    eyes: Transform,
    mantle: Transform,
    tail: Transform,
    wings: [Transform; 4],
    arms: [Arm; 2],
    gait: Gait,
}

/// Body pitch and the short inquisitive tilt peculiar to birds and hares.
fn posture(species: NpcSpecies, seconds: f32, idle: f32) -> (f32, f32) {
    let stoop = match species {
        NpcSpecies::Troll => 0.17,
        NpcSpecies::Goblin => 0.12,
        NpcSpecies::Ogre | NpcSpecies::Boar | NpcSpecies::Minotaur => 0.075,
        _ => 0.,
    };
    let tilt = match species {
        NpcSpecies::Owl => 0.29,
        NpcSpecies::Raven | NpcSpecies::Hawk | NpcSpecies::Hare => 0.15,
        _ => return (stoop, 0.),
    };
    (stoop, tilt * (seconds * 1.14).sin().powi(5) * idle)
}

impl Pose {
    pub fn sample(avatar: Avatar, motion: &ActorMotion, seconds: f32, reduced: bool) -> Self {
        let t = if reduced { 0. } else { seconds };
        let build = Build::for_avatar(avatar);
        let gait = Gait::sample(build, motion, reduced, t);
        let Gait {
            stride,
            run,
            lead,
            sway,
            pelvis,
            rebound,
            ..
        } = gait;
        let idle = 1. - stride;
        let gesture = Gesture::sample(avatar.role, t, idle);
        let breath = (1.81 * t + 0.24 * (0.73 * t).sin()).sin() * idle;
        let shift = (t * 0.87).sin() * idle;
        let species = avatar.costume.species;
        let (stoop, tilt) = posture(species, t, idle);
        let body = Transform::from_translation(pelvis)
            .with_rotation(
                Quat::from_rotation_y(lead * (0.087 + 0.069 * run) + 0.046 * shift + gesture.twist)
                    * Quat::from_rotation_x(
                        0.055 * stride + 0.145 * run + 0.012 * rebound - 0.016 * breath
                            + gesture.lean
                            + stoop,
                    )
                    * Quat::from_rotation_z(-0.026 * sway + 0.021 * shift),
            )
            .with_scale(build.torso * vec3(1., 1. + breath * 0.008, 1. + breath * 0.023));
        let head = Transform::from_translation(body.transform_point(vec3(0., 0.637, 0.032)))
            .with_rotation(
                Quat::from_rotation_y(
                    0.109 * (t * 0.71).sin() * idle + gesture.look - 0.025 * lead,
                ) * Quat::from_rotation_x(
                    -0.07 + 0.019 * breath + gesture.nod + 0.043 * run + 0.018 * rebound,
                ) * Quat::from_rotation_z(0.021 * shift - 0.014 * sway + tilt),
            )
            .with_scale(build.head);
        let mut eyes = head;
        eyes.scale.y *= blink(t);
        let mantle = body.mul_transform(Transform::from_xyz(0., 0.46, -0.1).with_rotation(
            Quat::from_rotation_x(
                0.058 + 0.17 * stride + 0.19 * run - 0.082 * rebound + 0.024 * (t * 2.85).sin(),
            ) * Quat::from_rotation_z(0.052 * (t * 1.4).sin() - 0.096 * lead),
        ));
        let tail = Transform::from_translation(pelvis + vec3(0., 0.016, -0.109 * build.waist))
            .with_rotation(if avatar.appearance.people == People::Foxfolk {
                // A slow sweep at rest. The brush trails the counter-rotation
                // of the hips, lifting and straightening as the stride opens.
                let sweep = (1.21 * t).sin() * 0.31 * idle + 0.23 * lead + 0.43 * run;
                let lift = (1.84 * t).sin() * 0.09 * idle + 0.18 * stride + 0.057 * rebound;
                Quat::from_rotation_y(sweep) * Quat::from_rotation_x(lift)
            } else {
                Quat::from_rotation_y((t * 1.54).sin() * 0.38 + lead * 0.28)
                    * Quat::from_rotation_x((t * 1.89).sin() * 0.18 + 0.26 * stride)
            });
        let arms = Arm::pair(body, build, &gait, &gesture, breath);
        let forward = gait.legs[0]
            .shin
            .translation
            .z
            .max(gait.legs[1].shin.translation.z);
        let lift = ((forward - 0.125) * 4.9).clamp(0., 1.) * stride;
        let hem = Transform::from_translation(body.transform_point(vec3(0., 0.07, -0.022 * lift)))
            .with_rotation(
                Quat::from_rotation_y(-0.105 * lead)
                    * Quat::from_rotation_x(-0.29 * lift)
                    * Quat::from_rotation_z(0.047 * sway),
            )
            .with_scale(vec3(
                build.hips,
                build.torso.y * (1. - 0.24 * lift),
                build.torso.z * build.waist,
            ));
        Self {
            stature: avatar.stature(),
            body,
            hem,
            head,
            locks: super::hair::Locks::sample(avatar, &gait, t),
            eyes,
            mantle,
            tail,
            wings: lineage::wings(species, body, &gait, t),
            arms,
            gait,
        }
    }

    pub fn at(&self, joint: Joint) -> Transform {
        let mut part = match joint {
            Joint::Body => self.body,
            Joint::Hem => self.hem,
            Joint::Head => self.head,
            Joint::Locks(i) => self.locks.at(self.head, i),
            Joint::Eyes => self.eyes,
            Joint::Mantle => self.mantle,
            Joint::Tail => self.tail,
            Joint::Wing(i) => self.wings[i],
            Joint::Sleeve(i) => self.arms[i].sleeve,
            Joint::Wrist(i) => self.arms[i].wrist,
            Joint::Thigh(i) => self.gait.legs[i].thigh,
            Joint::Shin(i) => self.gait.legs[i].shin,
            Joint::Shoe(i) => self.gait.legs[i].shoe,
        };
        // The origin is at the soles. Scale all attachments, including
        // wing tips, eyelids and jewellery, about exactly the same point.
        part.translation *= self.stature;
        part.scale *= self.stature;
        part
    }
}

/// Lids fall faster than they reopen. Uneven spacing and an occasional
/// second blink keep a long conversation from feeling metronomic.
fn blink(seconds: f32) -> f32 {
    let cycle = seconds.rem_euclid(14.86);
    let mut aperture: f32 = 1.;
    for beat in [3.51, 7.72, 8.04, 12.97] {
        let dt = cycle - beat;
        let opening = (dt.abs() / if dt < 0. { 0.073 } else { 0.125 }).min(1.);
        aperture = aperture.min(opening * opening * (3. - 2. * opening));
    }
    aperture.max(0.074)
}

/// A brief action between stretches of ordinary breathing. The cue and
/// arm follow-through die away as a patrolling actor starts to move.
struct Gesture {
    role: Option<NpcRole>,
    cue: f32,
    beat: f32,
    look: f32,
    nod: f32,
    lean: f32,
    twist: f32,
}

impl Gesture {
    fn sample(role: Option<NpcRole>, t: f32, idle: f32) -> Self {
        let cue = ((t * 0.83 - 2.8).cos().max(0.) * idle).powi(2);
        let beat = (t * 5.3).sin() * cue;
        let (look, nod, lean, twist) = match role {
            Some(NpcRole::Guide) => (0.22 * cue, 0.074 * beat, 0.024 * cue, 0.094 * cue),
            Some(NpcRole::Merchant) => (
                -0.24 * cue,
                0.16 * cue + 0.062 * beat,
                0.064 * cue,
                -0.15 * cue,
            ),
            Some(NpcRole::Warden) => (0.39 * cue, -0.1 * cue, -0.035 * cue, 0.18 * cue),
            Some(NpcRole::Enemy) => (-0.3 * cue, 0.067 * cue, 0.098 * idle, -0.12 * cue),
            Some(NpcRole::Villager) => (-0.13 * cue, 0.23 * cue, 0.03 * cue, 0.047 * beat),
            None => (0.13 * cue, 0.036 * beat, 0., 0.06 * cue),
        };
        Self {
            role,
            cue,
            beat,
            look,
            nod,
            lean,
            twist,
        }
    }

    fn arm(&self, s: f32) -> (f32, f32, f32, f32) {
        let q = self.cue;
        let b = self.beat;
        match self.role {
            // Welcome, offer a ware, survey the road, brace, check a cuff.
            Some(NpcRole::Guide) if s > 0. => (0.96 * q, 0.74 * q + 0.18 * b, 0.97 * q, 0.33 * q),
            Some(NpcRole::Merchant) if s < 0. => {
                (0.65 * q, 0.21 * q, 0.68 * q + 0.18 * b, 0.21 * b)
            }
            Some(NpcRole::Warden) if s > 0. => (1.28 * q, 0.38 * q, 1.35 * q, -0.36 * q),
            Some(NpcRole::Enemy) => (0.26 * q * s, 0.29 * q, 0.58 * q - 0.22 * b * s, 0.),
            Some(NpcRole::Villager) => (0.39 * q, 0.064 * q, 0.67 * q + 0.13 * b * s, -0.56 * q),
            None if s < 0. => (0.041 * q, 0.04 * q, 0.09 * q, 0.),
            _ => (0., 0., 0., 0.),
        }
    }
}
