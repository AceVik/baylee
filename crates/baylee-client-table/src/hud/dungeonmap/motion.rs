//! What moves on an open map (design §2.6): the sheet comes down and its
//! drawing comes up out of the paper, mist drifts, the lit rooms breathe, and
//! a room just entered lights up while its mist lifts.
//!
//! Everything here is a transform or a tint of what [`draw`](super::draw)
//! has spawned at rest: nothing is laid out or built again, and where the
//! player wants nothing to move it stays as it was spawned.

use super::MapMarker;
use baylee_client_core::dungeonmap::Walk;
use bevy::prelude::*;
use bevy::ui::{UiTransform, Val2};
use std::f32::consts::{PI, TAU};

/// How long the veil and the sheet take to come, in seconds.
const VEIL: f32 = 0.2;
const DOWN: f32 = 0.28;
/// When what is written on the sheet appears.
const WORDS: f32 = 0.1;
/// The sheet's size when it starts.
const SMALL: f32 = 0.94;
/// How far the mist drifts, and how long there and back takes.
const DRIFT: f32 = 6.0;
const TIDE: f32 = 7.0;
/// A room just entered: its light, its mount and its mist.
const RISE: f32 = 0.3;
const SWELL: f32 = 0.25;
const LIFT: f32 = 0.5;

/// Something painted that moves, as it is at rest.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Moves {
    /// A light that breathes between two strengths. It stands at the second
    /// where nothing moves, and rises first where the figure has just come.
    Breathes {
        /// Its faintest, its strongest and the seconds between two of them.
        low: f32,
        /// See `low`.
        high: f32,
        /// See `low`.
        every: f32,
        /// Whether the shown player stands in this room.
        here: bool,
    },
    /// A wisp of mist: which way it goes first.
    Drifts(f32),
    /// Mist that lay on a room until the figure came, this strong.
    Lifts(f32),
    /// The mount of the room the shown player stands in.
    Swells,
}

/// How long a sheet put away takes to go, and how much of that its drawing
/// takes to go under the paper.
const CLOSE: f32 = 0.15;
const UNDER: f32 = 0.06;

/// A sheet put away and on its way off the table, by its age.
#[derive(Component, Default)]
pub struct Closes(f32);

/// A part of the sheet that has just come, by its age.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Opens {
    part: Part,
    age: f32,
}

/// What a sheet is made of, as it comes and goes.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// The veil, this dark.
    Veil,
    /// The sheet.
    Sheet,
    /// The words on it.
    Words,
    /// What is painted on it.
    Ink,
    /// The blank paper over that.
    Blank,
}

impl Opens {
    pub(super) const fn new(part: Part) -> Self {
        Self { part, age: 0.0 }
    }
}

fn eased(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Seconds since the shown player's figure came to its room, while it is on
/// its way or has just arrived.
fn since(walk: Option<&Walk>) -> Option<f32> {
    walk.map(Walk::since_arrival)
}

impl Moves {
    /// Its strength now, for what has one.
    fn alpha(self, now: f32, since: Option<f32>, still: bool) -> Option<f32> {
        match self {
            Self::Breathes { high, .. } if still => Some(high),
            Self::Breathes {
                low,
                high,
                every,
                here,
            } => {
                let breath = 0.5 - 0.5 * (now * TAU / every).cos();
                let risen = since
                    .filter(|_| here)
                    .map_or(1.0, |since| eased(since / RISE));
                Some((low + (high - low) * breath) * risen)
            }
            Self::Lifts(_) if still => Some(0.0),
            Self::Lifts(strong) => {
                Some(since.map_or(0.0, |since| strong * (1.0 - eased(since / LIFT))))
            }
            Self::Drifts(_) | Self::Swells => None,
        }
    }

    /// How far it is moved and how much larger it is drawn.
    fn moved(self, now: f32, since: Option<f32>, still: bool) -> (f32, f32) {
        if still {
            return (0.0, 1.0);
        }
        match self {
            Self::Drifts(way) => (way * DRIFT * (now * TAU / TIDE).sin(), 1.0),
            Self::Lifts(_) => (
                0.0,
                since.map_or(1.0, |since| 1.0 + 0.35 * eased(since / LIFT)),
            ),
            Self::Swells => {
                let t = since.map_or(0.0, |since| (since / SWELL).clamp(0.0, 1.0));
                (0.0, 1.0 + 0.06 * (t * PI).sin())
            }
            Self::Breathes { .. } => (0.0, 1.0),
        }
    }
}

/// Moves what moves on the map.
#[allow(clippy::type_complexity)] // the sheet's parts, by what each may be
pub fn move_the_map(
    time: Res<Time>,
    mut commands: Commands,
    duel: Res<crate::Duel>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    markers: Query<&MapMarker>,
    mut painted: Query<(&Moves, &mut UiTransform, Option<&mut ImageNode>), Without<Opens>>,
    mut opening: Query<(
        Entity,
        &mut Opens,
        &mut UiTransform,
        &mut Visibility,
        Option<&mut ImageNode>,
        Option<&mut BackgroundColor>,
    )>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (entity, mut opens, mut at, mut shown, image, ground) in &mut opening {
        let age = if still { DOWN } else { opens.age };
        opens.age += time.delta_secs();
        match opens.part {
            Part::Veil => {
                if let Some(mut ground) = ground {
                    let dark = super::sheet::VEIL
                        .with_alpha(super::sheet::VEIL.alpha() * (age / VEIL).min(1.0));
                    ground.set_if_neq(BackgroundColor(dark));
                }
            }
            Part::Sheet => {
                at.scale = Vec2::splat(SMALL + (1.0 - SMALL) * eased(age / DOWN));
                if let Some(mut image) = image {
                    image.color.set_alpha((age / WORDS).min(1.0));
                }
            }
            Part::Words => {
                shown.set_if_neq(if age < WORDS {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                });
            }
            Part::Ink | Part::Blank => {}
        }
        if age >= DOWN {
            commands.entity(entity).try_remove::<Opens>();
        }
    }
    if painted.is_empty() {
        return;
    }
    let shown = markers.iter().find(|marker| marker.shown);
    let since = since(shown.and_then(|marker| duel.dungeons.walks.of(marker.player)));
    let now = time.elapsed_secs_wrapped();
    for (moves, mut at, image) in &mut painted {
        let (aside, large) = moves.moved(now, since, still);
        // A wisp may be drawn the other way round; that side it keeps.
        let scale = Vec2::new(large * at.scale.x.signum(), large);
        let aside = Val2::px(aside, 0.0);
        if at.translation != aside || at.scale != scale {
            at.translation = aside;
            at.scale = scale;
        }
        if let Some((mut image, alpha)) = image.zip(moves.alpha(now, since, still))
            && image.color.alpha().to_bits() != alpha.to_bits()
        {
            image.color.set_alpha(alpha);
        }
    }
}

/// Takes a sheet that was put away off the table: its drawing goes under the
/// blank paper, and the paper and the veil fade.
#[allow(clippy::type_complexity)] // the sheet's parts, by what each may be
pub fn close_the_map(
    time: Res<Time>,
    mut commands: Commands,
    mut closing: Query<(Entity, &mut Closes)>,
    kin: Query<&Children>,
    mut parts: Query<(
        &Part,
        &mut Visibility,
        &mut UiTransform,
        Option<&mut ImageNode>,
        Option<&mut BackgroundColor>,
    )>,
) {
    for (root, mut closes) in &mut closing {
        closes.0 += time.delta_secs();
        let age = closes.0;
        if age >= CLOSE {
            commands.entity(root).despawn();
            continue;
        }
        let left = 1.0 - ((age - UNDER) / (CLOSE - UNDER)).max(0.0);
        for part in kin.iter_descendants(root) {
            let Ok((part, mut shown, mut at, image, ground)) = parts.get_mut(part) else {
                continue;
            };
            match (part, image, ground) {
                (Part::Veil, _, Some(mut ground)) => {
                    let dark = super::sheet::VEIL.alpha() * (1.0 - age / CLOSE);
                    ground.0.set_alpha(dark);
                }
                (Part::Sheet, Some(mut image), _) => {
                    image.color.set_alpha(left);
                    at.scale = Vec2::splat(SMALL + (1.0 - SMALL) * left);
                }
                (Part::Blank, Some(mut image), _) if age < UNDER => {
                    image.color.set_alpha(age / UNDER);
                }
                (Part::Ink, ..) if age < UNDER => {}
                _ => {
                    shown.set_if_neq(Visibility::Hidden);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAMP: Moves = Moves::Breathes {
        low: 0.68,
        high: 0.78,
        every: 3.2,
        here: true,
    };

    /// The room walked to stays dark and misty until the figure is there,
    /// then lights up and clears.
    #[test]
    fn a_room_lights_up_when_the_figure_has_come() {
        let mist = Moves::Lifts(0.4);
        let at = |since| {
            (
                LAMP.alpha(1.0, Some(since), false).unwrap(),
                mist.alpha(1.0, Some(since), false).unwrap(),
            )
        };
        let (on_the_way, there, after) = (at(-0.4), at(0.1), at(0.6));
        assert!(on_the_way.0.abs() < 1e-6 && (on_the_way.1 - 0.4).abs() < 1e-6);
        assert!(there.0 > 0.2 && there.0 < after.0);
        assert!(there.1 > 0.0 && there.1 < 0.4 && after.1.abs() < 1e-6);
        assert!(Moves::Swells.moved(1.0, Some(0.125), false).1 > 1.05);
        assert!((Moves::Swells.moved(1.0, Some(0.5), false).1 - 1.0).abs() < 1e-5);
    }

    /// Where nothing may move everything stands as it was drawn.
    #[test]
    fn a_still_map_stands() {
        for moves in [LAMP, Moves::Drifts(1.0), Moves::Lifts(0.4), Moves::Swells] {
            for now in [0.0, 1.3, 5.0] {
                assert_eq!(moves.moved(now, Some(0.1), true), (0.0, 1.0));
            }
        }
        assert_eq!(LAMP.alpha(2.0, Some(-0.2), true), Some(0.78));
        assert_eq!(Moves::Lifts(0.4).alpha(2.0, Some(-0.2), true), Some(0.0));
        // Unwatched, a lamp breathes and never leaves its bounds.
        for step in 0..40_u8 {
            let alpha = LAMP.alpha(f32::from(step) * 0.1, None, false).unwrap();
            assert!((0.679..=0.781).contains(&alpha));
        }
    }
}
