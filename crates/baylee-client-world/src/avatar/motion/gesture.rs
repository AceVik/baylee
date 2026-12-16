//! Short gestures layered on a planted stance. Keep the weight transfer,
//! breathing and gestures on one clock, independent of the distance-based
//! stride and of the real-time conversation cues.

use super::{Attention, Avatar, People, SIDES};
use baylee_world_protocol::NpcRole;

pub(super) fn tempo(people: People) -> f32 {
    match people {
        People::Dwarf | People::Stoneborn => 0.86,
        People::Vampire => 0.78,
        People::Elf => 0.94,
        People::Riverfolk => 0.91,
        People::Human => 1.,
        People::Catfolk => 1.09,
        People::Foxfolk => 1.16,
    }
}

pub(super) struct Gesture {
    role: Option<NpcRole>,
    people: People,
    cue: f32,
    beat: f32,
    speaking: f32,
    pub look: f32,
    pub nod: f32,
    pub tilt: f32,
    pub aperture: f32,
    pub lean: f32,
    pub twist: f32,
}

impl Gesture {
    pub fn sample(avatar: Avatar, t: f32, idle: f32, attention: Attention) -> Self {
        let people = avatar.appearance.people;
        let role = avatar.role;
        let engaged = attention.engaged;
        // The gaze leads the hands, the elbow relaxes last. Vary the
        // duration and strength of each cue during longer waits.
        let phase = t * 0.83 - 2.8 + 0.23 * (0.67 * t).sin();
        let strength = idle * (1. - engaged) * (0.81 + 0.19 * (1.37 * t).sin());
        let turn = phase.cos().max(0.).powi(2) * strength;
        let cue = (phase - 0.24).cos().max(0.).powi(2) * strength;
        let beat = (t * 4.7).sin() * cue;
        let (look, nod, lean, twist, tilt) = match role {
            Some(NpcRole::Guide) => (0.22, 0.074 * beat, 0.024, 0.094, -0.042),
            Some(NpcRole::Merchant) => (-0.24, 0.16 * turn + 0.062 * beat, 0.064, -0.15, 0.026),
            Some(NpcRole::Warden) => (0.39, -0.1 * turn, -0.035, 0.18, 0.),
            Some(NpcRole::Enemy) => (-0.3, 0.067 * turn, 0., -0.12, -0.032),
            Some(NpcRole::Villager) => (-0.13, 0.23 * turn, 0.03, -0.072, 0.043),
            None => match people {
                People::Catfolk => (-0.32, 0.023 * beat, 0.04, -0.11, 0.115),
                People::Foxfolk => (0.34, -0.08 * turn, 0.049, 0.14, -0.092),
                People::Dwarf | People::Stoneborn => (0.14, 0.17 * turn, 0.046, 0.095, 0.),
                People::Elf => (0.21, -0.105 * turn, -0.019, 0.095, 0.047),
                People::Riverfolk => (-0.19, 0.107 * turn, 0.03, -0.105, 0.068),
                People::Vampire => (-0.17, -0.052 * turn, -0.036, -0.132, -0.041),
                People::Human => (-0.18, 0.08 * turn + 0.024 * beat, 0.025, -0.087, 0.019),
            },
        };
        // Greet the visitor with a nod, then punctuate the conversation
        // with smaller, uneven beats while keeping eye contact.
        let seconds = attention.talking;
        let greeting = (1. - ((seconds - 0.44) / 0.4).powi(2)).max(0.).powi(2);
        let emphasis = (seconds * 1.79 - 1.5 + 0.36 * (0.83 * seconds).sin())
            .cos()
            .max(0.)
            .powi(2);
        let focus = idle * engaged;
        let speaking = focus * (0.17 + 0.53 * emphasis);
        let scan = 0.078 * (t * 0.71).sin() + 0.023 * (t * 1.93).sin();
        let stoop = if role == Some(NpcRole::Enemy) {
            0.098 * idle
        } else {
            0.
        };
        Self {
            role,
            people,
            cue,
            beat,
            speaking,
            look: look * turn + scan * idle * (1. - 0.73 * engaged) + attention.gaze.x * idle,
            nod: nod + attention.gaze.y * idle + focus * (0.147 * greeting + 0.041 * emphasis),
            tilt: tilt * turn + 0.048 * focus * (1.38 * seconds).sin(),
            aperture: 1. - 0.082 * turn - 0.11 * focus * greeting + 0.041 * speaking,
            lean: stoop + lean * turn + 0.029 * speaking,
            twist: twist * turn + 0.044 * focus * (1.26 * seconds).sin(),
        }
    }

    pub fn ears(&self, rest: f32, idle: f32) -> [f32; 2] {
        if !matches!(self.people, People::Catfolk | People::Foxfolk) {
            return [0.; 2];
        }
        // Stagger the ears: one tracks a sound, then the other catches up.
        SIDES.map(|s| {
            let tick = (2.18 * rest - 3.9 - 0.31 * s).cos().max(0.).powi(8);
            let accent = 0.68 + 0.32 * s * (0.94 * rest).sin();
            (tick * accent + (s * self.look).max(0.)) * idle
        })
    }

    /// Upper arm pitch and spread, elbow flexion and inward/outward turn.
    /// Keep a relaxed counterpose on the opposite side.
    pub fn arm(&self, s: f32) -> (f32, f32, f32, f32) {
        let q = self.cue;
        let b = self.beat;
        let (raise, spread, bend, turn) = match self.role {
            Some(NpcRole::Guide) if s > 0. => (0.81 * q, 0.56 * q + 0.12 * b, 0.87 * q, 0.23 * q),
            Some(NpcRole::Merchant) if s < 0. => {
                (0.65 * q, 0.21 * q, 0.68 * q + 0.18 * b, 0.21 * b)
            }
            Some(NpcRole::Warden) if s > 0. => (1.12 * q, 0.31 * q, 1.29 * q, -0.31 * q),
            Some(NpcRole::Enemy) => (0.26 * q * s, 0.29 * q, 0.58 * q - 0.22 * b * s, 0.),
            Some(NpcRole::Villager) => (0.39 * q, 0.064 * q, 0.67 * q + 0.13 * b * s, -0.45 * q),
            None => return self.traveller(s),
            _ => (-0.041 * q, 0.036 * q, 0.08 * q, 0.),
        };
        let leads_left = matches!(self.role, Some(NpcRole::Merchant | NpcRole::Villager));
        let offer = self.speaking * if leads_left == (s < 0.) { 1. } else { 0.24 };
        (
            raise + 0.64 * offer,
            spread + 0.16 * offer,
            bend + 0.96 * offer,
            turn - 0.15 * offer,
        )
    }

    fn traveller(&self, side: f32) -> (f32, f32, f32, f32) {
        let q = self.cue;
        let b = self.beat;
        match self.people {
            // Paws lift and settle after turning towards a sound.
            People::Catfolk if side < 0. => (0.18 * q, 0.12 * q, 0.72 * q + 0.091 * b, -0.15 * q),
            People::Foxfolk if side > 0. => (0.27 * q, 0.11 * q, 0.58 * q - 0.092 * b, 0.14 * q),
            // Inspect a bracer, sweep out a hand or pull a cuff up.
            People::Dwarf | People::Stoneborn if side > 0. => {
                (0.34 * q, 0.063 * q, 0.8 * q, -0.35 * q)
            }
            People::Riverfolk if side < 0. => (0.37 * q, 0.22 * q + 0.043 * b, 0.45 * q, 0.18 * q),
            People::Vampire if side < 0. => (0.3 * q, 0.04 * q, 1.03 * q, -0.32 * q),
            People::Elf if side > 0. => (0.17 * q, 0.17 * q, 0.34 * q, 0.13 * q),
            People::Human if side < 0. => (0.14 * q, 0.09 * q, 0.47 * q, -0.18 * q),
            _ => (-0.091 * q, 0.04 * q, 0.16 * q - 0.036 * b, 0.),
        }
    }
}
