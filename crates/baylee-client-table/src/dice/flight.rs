//! Dice in the air and on the felt: their entities, and where each stands at
//! any moment of a throw.

use baylee_dice::{
    render::DiceMaterial,
    throw::{Contact, Path},
};
use bevy::prelude::*;

use super::kit::{Kit, Model};
use crate::DuelPhase;

/// How long a throw takes to grow out of nothing, and to go again.
const GROW: f32 = 0.115;
pub(crate) const EXIT: f32 = 0.22;

/// How long the one that won takes to be held up, how high that is in radii,
/// how much larger it is drawn then, and how much more light falls through.
const RAISE: f32 = 0.55;
const HIGH: f32 = 0.3;
const LARGER: f32 = 0.4;
const BRIGHTER: f32 = 1.6;

/// The preview's throws are numbered from here: it and the table each clear
/// away their own.
pub(crate) const PREVIEW: u64 = 1 << 63;

/// A frame hitch must not dump a backlog of taps into the mixer.
const STALE: f32 = 0.125;

/// One die of a throw.
pub(crate) struct Die {
    pub model: Model,
    pub path: Path,
    /// Where its middle comes to rest, from the throw's: X to the right, Y
    /// towards the thrower, in radii.
    pub foot: Vec2,
}

/// Dice thrown together.
pub(crate) struct Flight {
    pub number: u64,
    pub dice: Vec<Die>,
    pub seconds: f32,
    /// When the last of them lies still.
    pub still: f32,
    /// How long they lie before they go.
    pub hold: f32,
    /// How much light each clear die gathers on the felt.
    pub gather: f32,
    /// When it was first seen, where that is not at its start.
    begun: f32,
    /// Since when it has been the one that won, and is held up for it.
    crowned: Option<f32>,
}

/// Where on the table a throw is, how large, and which way it faces.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub origin: Vec3,
    pub radius: f32,
    pub heading: Quat,
}

impl Place {
    /// How far a die held up moves from the middle of the table: as far as it
    /// grows, so that it covers no more of the dial than it did.
    fn away(&self, raised: f32) -> Vec3 {
        let out = self.origin.with_y(0.0).normalize_or_zero();
        out * (raised * (LARGER + HIGH * 0.5) * self.radius)
    }

    /// How far what stands under a die moves with it: on by as much, and down
    /// the window by what the die grew.
    pub(super) fn under(&self, raised: f32) -> Vec3 {
        self.away(raised) + Vec3::Z * (raised * LARGER * self.radius)
    }
}

/// A die of a flight, or its shadow. Nobody touches anything while it rolls,
/// and it is no change of the game either: it asks for the full rate itself.
#[derive(Component)]
#[require(crate::quality::OnTheMove)]
pub(crate) struct Piece {
    flight: u64,
    die: usize,
    pub(super) shadow: bool,
}

/// Where a piece stands this frame. It was sampled at the presentation
/// clock, unlike a card's goal: easing towards it would delay a contact
/// against its sound.
#[derive(Component)]
pub(crate) struct Sampled(Transform);

/// The pieces a throw is drawn with.
pub(crate) type Pieces<'w, 's> = Query<
    'w,
    's,
    (
        &'static Piece,
        &'static MeshMaterial3d<DiceMaterial>,
        &'static mut Sampled,
        &'static mut Visibility,
    ),
>;

impl Flight {
    /// `dice` thrown together, to lie for `hold` seconds.
    pub(crate) fn new(number: u64, dice: Vec<Die>, hold: f32) -> Self {
        let still = dice.iter().map(|die| die.path.still()).fold(0.0, f32::max);
        // One stone's light is a jewel; that of ten is a lamp.
        let gather = 1.0 / (1.0 + 0.16 * (dice.len().max(1) - 1) as f32);
        Self {
            number,
            dice,
            seconds: 0.0,
            still,
            hold,
            gather,
            begun: 0.0,
            crowned: None,
        }
    }

    /// Holds it up as the one that won.
    pub(crate) fn crown(&mut self) {
        self.crowned = Some(self.seconds);
    }

    /// How far it is held up: from 0 on the felt to 1, a touch past that on
    /// the way, and at once where motion is reduced.
    pub(crate) fn raised(&self, reduced: bool) -> f32 {
        let Some(since) = self.crowned else {
            return 0.0;
        };
        if reduced {
            return 1.0;
        }
        let t = (self.seconds - since) / RAISE;
        1.0 - (-5.0 * t).exp() * (6.0 * t).cos()
    }

    /// Leaves out what comes before `seconds`.
    pub(crate) fn begin_at(&mut self, seconds: f32) {
        self.begun = seconds.max(0.0);
        self.seconds = self.begun;
    }

    /// Whether it is on its way out.
    pub(crate) fn leaving(&self) -> bool {
        self.seconds >= self.still + self.hold
    }

    /// Whether a die still moves.
    pub(crate) fn rolling(&self) -> bool {
        self.seconds < self.still
    }

    /// Whether it has gone.
    pub(crate) fn over(&self) -> bool {
        self.seconds >= self.still + self.hold + EXIT
    }

    /// Lets time pass, and tells `hit` of each die's hardest news: which die
    /// touched the felt, for the how manieth time, and how.
    ///
    /// Where motion is reduced the dice lie at once, with one quiet tap.
    pub(crate) fn step(
        &mut self,
        delta: f32,
        reduced: bool,
        mut hit: impl FnMut(usize, usize, Contact),
    ) {
        if reduced && self.rolling() {
            self.seconds = self.still;
            if let Some((step, contact)) = self
                .dice
                .first()
                .and_then(|die| die.path.contacts().iter().copied().enumerate().next_back())
            {
                hit(0, step, contact);
            }
            return;
        }
        let (previous, rolling) = (self.seconds, self.rolling());
        self.seconds += delta;
        if !rolling {
            return;
        }
        for (index, die) in self.dice.iter().enumerate() {
            let contacts = die.path.contacts();
            let last = contacts.iter().rposition(|contact| {
                previous < contact.at
                    && contact.at <= self.seconds
                    && self.seconds - contact.at < STALE
            });
            if let Some(step) = last {
                hit(index, step, contacts[step]);
            }
        }
    }

    /// How large the dice are drawn: they grow in and go again, or are there
    /// from the start where motion is reduced.
    pub(crate) fn scale(&self, reduced: bool) -> f32 {
        if reduced {
            return 1.0;
        }
        let t = ((self.seconds - self.begun) / GROW)
            .min((self.still + self.hold + EXIT - self.seconds) / EXIT)
            .clamp(0.0, 1.0);
        t * t * 2.0_f32.mul_add(-t, 3.0)
    }

    /// Spawns a die and a shadow each. They are drawn from the first
    /// [`Self::stand`] on.
    pub(crate) fn spawn(
        &self,
        commands: &mut Commands,
        kit: &Kit,
        materials: &mut Assets<DiceMaterial>,
    ) {
        for (die, Die { model, .. }) in self.dice.iter().enumerate() {
            for shadow in [false, true] {
                let (mesh, skin) = if shadow {
                    (kit.ground.clone(), materials.add(model.shadow.clone()))
                } else {
                    (model.mesh.clone(), model.skin.clone())
                };
                commands.spawn((
                    Piece {
                        flight: self.number,
                        die,
                        shadow,
                    },
                    Mesh3d(mesh),
                    MeshMaterial3d(skin),
                    Sampled(Transform::IDENTITY),
                    Transform::IDENTITY,
                    Visibility::Hidden,
                    Pickable::IGNORE,
                    DespawnOnExit(DuelPhase::Playing),
                ));
            }
        }
    }

    /// Puts every piece of this flight where it is now.
    pub(crate) fn stand(
        &self,
        place: &Place,
        reduced: bool,
        materials: &mut Assets<DiceMaterial>,
        pieces: &mut Pieces,
    ) {
        let scale = self.scale(reduced);
        let raised = self.raised(reduced);
        let away = place.away(raised);
        let r = (place.radius * scale * raised.mul_add(LARGER, 1.0)).max(0.0001);
        let gather = self.gather * raised.mul_add(BRIGHTER, 1.0);
        for (piece, skin, mut sampled, mut visibility) in pieces {
            if piece.flight != self.number {
                continue;
            }
            let Some(die) = self.dice.get(piece.die) else {
                continue;
            };
            let body = &die.model.body;
            let mut pose = die.path.at(body, self.seconds);
            pose.position.y += raised * HIGH;
            let along = pose.position.with_y(0.0) + Vec3::new(die.foot.x, 0.0, die.foot.y);
            let point = place.origin + away + place.heading * along * place.radius;
            let target = if piece.shadow {
                let Some(mut shadow) = materials.get_mut(&skin.0) else {
                    continue;
                };
                let (middle, width) = shadow
                    .finish
                    .fall(body, &pose, place.heading, scale, gather);
                let offset = Vec3::new(middle.x, 0.0, middle.y);
                Transform::from_translation(point + place.heading * offset * r)
                    .with_rotation(
                        place.heading * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
                    )
                    .with_scale(Vec3::splat(r * width))
            } else {
                Transform::from_translation(point + Vec3::Y * (pose.position.y * r))
                    .with_rotation(place.heading * pose.rotation)
                    .with_scale(Vec3::splat(r))
            };
            if sampled.0 != target {
                sampled.0 = target;
            }
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}

/// Takes the pieces of the flights that are over off the table.
pub(crate) fn clear(
    commands: &mut Commands,
    pieces: &Query<(Entity, &Piece)>,
    over: impl Fn(u64) -> bool,
) {
    for (entity, piece) in pieces {
        if over(piece.flight) {
            commands.entity(entity).despawn();
        }
    }
}

/// The dice's own `glide`: they are where they were sampled.
pub(crate) fn settle(mut pieces: Query<(&Sampled, &mut Transform), Changed<Sampled>>) {
    for (sampled, mut transform) in &mut pieces {
        transform.set_if_neq(sampled.0);
    }
}
