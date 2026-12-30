//! The materials as numbers. `dice.wesl` draws them; what the names mean is
//! here, so that a new colour is a line and not a shader.

use crate::{
    atlas::{COLUMNS, Sheet},
    marks::Mark,
    skin::core,
    solid::Shape,
    throw::{Body, Pose},
};
use glam::{Quat, Vec2, Vec3, Vec4};

/// What a die is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Look {
    /// Cast resin, warm white, its marks filled dark.
    Ivory,
    /// Cast resin, blue black, its marks filled light.
    Onyx,
    /// Clear crystal.
    #[default]
    Rock,
    /// Blue crystal.
    Sapphire,
    /// Green crystal.
    Emerald,
    /// Red crystal.
    Ruby,
    /// Violet crystal.
    Amethyst,
    /// Golden crystal.
    Topaz,
    /// Grey brown crystal.
    Smoke,
    /// Crystal whose colours wander with the eye.
    Rainbow,
    /// Minted metal, what a coin is made of.
    Gold,
    /// White metal.
    Silver,
    /// Red metal.
    Copper,
}

/// How a material is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Opaque, a clear coat over a pigment.
    Resin,
    /// Clear, cut, light runs through it.
    Crystal,
    /// Struck: its marks stand up from a duller field.
    Metal,
}

/// A material's numbers, all colours linear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    /// Which formula.
    pub kind: Kind,
    /// Resin: the pigment. Metal: what it throws back. Crystal: how much of
    /// each colour is left of light that has run one radius through it.
    pub body: [f32; 3],
    /// What a mark is filled with.
    pub ink: [f32; 3],
    /// Crystal: how strongly a mark lights the body round it.
    pub lit: f32,
    /// Crystal: the light it gathers on the felt under it.
    pub pool: [f32; 3],
    /// Crystal: how far its colours wander, 0 for a plain colour.
    pub wander: f32,
}

impl Paint {
    /// Crystal in the colour of somebody's seat, as it is shown on a screen,
    /// each channel from 0 to 1: the light of its hue goes through, the rest
    /// is swallowed, and a dull colour gives a smoky stone.
    #[must_use]
    pub fn seat(colour: [f32; 3]) -> Self {
        let most = colour.into_iter().fold(0.05, f32::max);
        let left = colour.map(|c| (c / most).powf(3.2) * most.powf(0.7));
        let pale = left.into_iter().sum::<f32>() > 1.5;
        let ink = if pale { [16, 30, 52] } else { [255, 249, 230] };
        Self {
            kind: Kind::Crystal,
            body: left.map(|c| c.clamp(0.03, 0.96)),
            ink: shown(ink),
            lit: if pale { 0.0 } else { 0.5 },
            pool: colour.map(|c| (c / most).powf(2.2) * 0.9),
            wander: 0.0,
        }
    }

    /// How far a die in it is rounded, in radii. A cut stone keeps its
    /// edges; cast resin was polished in a drum.
    #[must_use]
    pub const fn rounding(&self) -> f32 {
        match self.kind {
            Kind::Crystal => 0.022,
            Kind::Resin | Kind::Metal => 0.052,
        }
    }
}

/// A display colour's channel as light.
fn linear(channel: u8) -> f32 {
    let c = f32::from(channel) / 255.0;
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn shown(rgb: [u8; 3]) -> [f32; 3] {
    rgb.map(linear)
}

/// The resin pair's two colours, as they are shown on a screen.
pub const IVORY: [u8; 3] = [253, 246, 218];
/// See [`IVORY`].
pub const ONYX: [u8; 3] = [19, 27, 40];

impl Look {
    /// What a die can be made of, the crystals first. No metal: a figure
    /// struck in the metal it stands on is lost on a small face.
    pub const DICE: [Self; 10] = [
        Self::Rock,
        Self::Sapphire,
        Self::Emerald,
        Self::Ruby,
        Self::Amethyst,
        Self::Topaz,
        Self::Smoke,
        Self::Rainbow,
        Self::Ivory,
        Self::Onyx,
    ];

    /// What a coin is minted from. It can be made of anything a die can, too.
    pub const COINS: [Self; 3] = [Self::Gold, Self::Silver, Self::Copper];

    /// Its numbers.
    #[must_use]
    pub fn paint(self) -> Paint {
        let resin = |body, ink| Paint {
            kind: Kind::Resin,
            body: shown(body),
            ink: shown(ink),
            lit: 0.0,
            pool: [0.0; 3],
            wander: 0.0,
        };
        let crystal = |body: [f32; 3], pool: [u8; 3], ink: [u8; 3], lit: f32| Paint {
            kind: Kind::Crystal,
            body,
            ink: shown(ink),
            lit,
            pool: shown(pool),
            wander: 0.0,
        };
        let metal = |body: [f32; 3]| Paint {
            kind: Kind::Metal,
            body,
            ink: body,
            lit: 0.0,
            pool: [0.0; 3],
            wander: 0.0,
        };
        match self {
            Self::Gold => metal([1.0, 0.70, 0.27]),
            Self::Silver => metal([0.93, 0.94, 0.96]),
            Self::Copper => metal([0.96, 0.52, 0.34]),
            Self::Ivory => resin(IVORY, ONYX),
            Self::Onyx => resin(ONYX, IVORY),
            Self::Rock => crystal([0.90, 0.95, 0.98], [196, 216, 236], [16, 30, 52], 0.0),
            Self::Sapphire => crystal([0.05, 0.22, 0.86], [44, 110, 255], [255, 250, 232], 0.5),
            Self::Emerald => crystal([0.04, 0.70, 0.26], [22, 214, 110], [255, 250, 226], 0.5),
            Self::Ruby => crystal([0.84, 0.035, 0.10], [255, 34, 62], [255, 246, 228], 0.5),
            Self::Amethyst => crystal([0.48, 0.12, 0.82], [176, 76, 255], [255, 247, 236], 0.5),
            Self::Topaz => crystal([0.93, 0.40, 0.03], [255, 158, 30], [255, 248, 226], 0.5),
            Self::Smoke => crystal([0.34, 0.27, 0.23], [168, 140, 118], [255, 246, 224], 0.4),
            Self::Rainbow => Paint {
                wander: 1.0,
                ..crystal([0.62, 0.62, 0.68], [206, 196, 240], [255, 253, 246], 0.5)
            },
        }
    }
}

/// What the shader is told of a die, or of its shadow: `Finish` in
/// `dice.wesl`, field by field.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "bevy", derive(bevy::render::render_resource::ShaderType))]
pub struct Finish {
    /// Pigment, or what a radius of crystal swallows; then the kind.
    pub body: Vec4,
    /// What a mark is filled with, and how it lights a crystal.
    pub ink: Vec4,
    /// The light that lies under a crystal, and how its colours wander.
    pub pool: Vec4,
    /// The circle that fits a face, the number of slabs, the mark sheet's
    /// columns and rows.
    pub form: Vec4,
    /// A shadow's strength, the die's height and the quad's width. A die's:
    /// how far the marks step back that do not say the result, and the cell
    /// of the mark whose side of a coin is dull. Last the grain of the light
    /// the shape gathers.
    pub ground: Vec4,
    /// How far the light throws a shadow, how the die is turned on the felt,
    /// and how much light it gathers there.
    pub thrown: Vec4,
    /// The die's reach in 24 directions, a full turn from X towards Z.
    pub reach: [Vec4; 6],
    /// Faces in pairs that look away from each other: a direction, and the
    /// distance of the one that looks along it.
    pub slabs: [Vec4; 10],
    /// The distance of the other one, far off where there is none.
    pub backs: [Vec4; 3],
}

/// The level direction the table's light falls in, for a drop of one.
const RAY: Vec3 = Vec3::new(0.58, 0.0, 0.67);

/// Which formula of the shader a [`Finish`] asks for.
const GROUND: f32 = 2.0;

impl Finish {
    /// A die of `body` in `paint`, its marks on `sheet`.
    #[must_use]
    pub fn die(paint: &Paint, body: &Body, sheet: Sheet) -> Self {
        let (tone, kind) = match paint.kind {
            Kind::Resin => (Vec3::from_array(paint.body), 0.0),
            // Light is swallowed by the length of its way: a logarithm here
            // is a product there.
            Kind::Crystal => (
                Vec3::from_array(paint.body)
                    .max(Vec3::splat(1e-3))
                    .map(f32::ln),
                1.0,
            ),
            Kind::Metal => (Vec3::from_array(paint.body), 3.0),
        };
        let solid = body.solid();
        let shrink = core(body.rounding());
        let mut slabs = [Vec4::ZERO; 10];
        let mut backs = [9.0_f32; 12];
        let mut count = 0;
        for face in &solid.faces {
            let far = face.offset * shrink + body.rounding();
            let across = slabs[..count]
                .iter()
                .position(|slab| slab.truncate().dot(face.normal) < -0.9999);
            if let Some(across) = across {
                backs[across] = far;
            } else {
                slabs[count] = face.normal.extend(far);
                count += 1;
            }
        }
        // The more faces are seen at once, the farther those step back that
        // do not say the result. A d4 and a d3 say it on several faces, none
        // of which looks up: less than nothing means by the upright mark.
        let (says, grain) = match solid.shape {
            Shape::D3 => (-0.95, 0.62),
            Shape::D4 => (-0.95, 0.54),
            Shape::Coin => (0.0, 0.80),
            Shape::D6 => (0.80, 0.70),
            Shape::D8 => (0.80, 0.86),
            Shape::D10 => (0.95, 1.02),
            Shape::D12 => (1.15, 1.14),
            Shape::D20 => (1.25, 1.36),
        };
        // The upkeep dice's marks are pictures, all as loud as ever.
        let says = if sheet == Sheet::Upkeep { 0.0 } else { says };
        let dull = f32::from(sheet.cell(Mark::Lost));
        let first = &solid.faces[0];
        let around: Vec<Vec3> = first.corners.iter().map(|&c| solid.corner(c)).collect();
        let edge = (around[1] - around[0]).normalize();
        let fits = (first.normal * first.offset - around[0])
            .cross(edge)
            .length()
            * shrink;
        Self {
            body: tone.extend(kind),
            ink: Vec3::from_array(paint.ink).extend(paint.lit),
            pool: Vec3::from_array(paint.pool).extend(paint.wander),
            form: Vec4::new(fits, count as f32, COLUMNS as f32, sheet.rows() as f32),
            ground: Vec4::new(says, dull, 0.0, grain),
            thrown: Vec4::ZERO,
            reach: [Vec4::ZERO; 6],
            slabs,
            backs: [0, 4, 8].map(|k| Vec4::from_slice(&backs[k..k + 4])),
        }
    }

    /// The shadow of such a die.
    #[must_use]
    pub fn shadow(mut self) -> Self {
        self.body.w = GROUND;
        self
    }

    /// Whether it is a shadow.
    #[must_use]
    pub fn lies_on_the_felt(&self) -> bool {
        (self.body.w - GROUND).abs() < 0.5
    }

    /// Puts the shadow under `pose`, where the throw's own space is turned
    /// by `heading` on the table. Returns the middle of its quad from the
    /// foot of the die and the quad's width, in radii: halfway between the
    /// dark under the die and the shadow the light throws, with room for
    /// its soft edge.
    ///
    /// `strength` fades the whole of it, `gather` the light in it, which is
    /// too much of a good thing under ten dice.
    pub fn fall(
        &mut self,
        body: &Body,
        pose: &Pose,
        heading: Quat,
        strength: f32,
        gather: f32,
    ) -> (Vec2, f32) {
        let height = body.clearance(pose);
        let ray = heading.inverse() * RAY;
        let cast = Vec2::new(ray.x, ray.z) * pose.position.y;
        let width = 4.8 + height * 1.8;
        self.ground = Vec4::new(strength, height, width, self.ground.w);
        let side = pose.rotation * Vec3::X + pose.rotation * Vec3::Y * 0.37;
        let clear = if self.pool.truncate() == Vec3::ZERO {
            0.0
        } else {
            gather
        };
        self.thrown = cast.extend(side.z.atan2(side.x)).extend(clear);
        let reach = body.outline(pose.rotation, ray);
        for (row, four) in self.reach.iter_mut().zip(reach.as_chunks::<4>().0) {
            *row = Vec4::from_array(*four);
        }
        (cast * 0.5, width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Shape, solid::Solid};

    /// A shadow is blended and drawn last. A die taken for one is drawn
    /// before its own shadow and lies in the dark.
    #[test]
    fn no_material_is_taken_for_a_shadow() {
        for look in Look::DICE.into_iter().chain(Look::COINS) {
            let paint = look.paint();
            let body = Body::new(Solid::new(Shape::Coin), paint.rounding());
            let finish = Finish::die(&paint, &body, Sheet::Plain);
            assert!(!finish.lies_on_the_felt(), "{look:?}");
            assert!(finish.shadow().lies_on_the_felt(), "{look:?}");
        }
    }
}
