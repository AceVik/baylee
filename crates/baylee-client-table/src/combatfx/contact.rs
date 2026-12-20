//! A single fan mesh draws all the splinters from one hit. Small beads of
//! light follow a raised arc back to the controller of a lifelink source.
use super::{DuelStage, Impact, TABLE_Y, filmed, hits::Hit, impact_color};
use baylee_client_core::combat::LineEnd;
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod ribbons;

/// Time until the leading tip arrives, shared by the visual contact, its
/// sound and any combat damage reported in the same frame.
pub(super) const APPROACH: f32 = 0.16;
const MAX_TRAIL: f32 = 2.45;

fn sparks() -> Mesh {
    let mut positions = Vec::with_capacity(27);
    for i in 0..9 {
        let axis = Vec2::from_angle(TAU * f32::from(i as u8) / 9.);
        let inner = axis * 0.26;
        let half = axis.perp() * 0.020;
        let length = [0.63, 0.43, 0.54][i % 3];
        for p in [inner - half, axis * length, inner + half] {
            positions.push(p.extend(0.).to_array());
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 0., 1.]; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
}

pub(super) fn geometry(meshes: &mut Assets<Mesh>) -> [Handle<Mesh>; 4] {
    [
        meshes.add(ribbons::halo()),
        meshes.add(ribbons::blade()),
        meshes.add(sparks()),
        meshes.add(Circle::new(0.074)),
    ]
}

#[derive(Clone, Copy)]
pub(super) enum Shape {
    Ring,
    Sweep { start: Vec3, end: Vec3 },
    Sparks(f32),
    Life { start: Vec3, end: Vec3 },
}

impl Shape {
    pub(super) fn pose(self, at: &mut Transform, t: f32, still: bool) -> f32 {
        let mut alpha = (1. - t).powi(2) * 0.85;
        at.scale = match self {
            Self::Ring if still => Vec3::ONE,
            Self::Ring => Vec3::splat(0.85 + 1.70 * (1. - (1. - t).powi(4))),
            _ if still => return 0.,
            Self::Sweep { start, end } => {
                // Reciprocal hits pass on opposite sides, even on a rotated
                // table. Let the tail catch up once the tip reaches the ring.
                let travel = (2. * t).min(1.);
                let fade = (2. * (1. - t)).min(1.);
                let axis = (end - start) * Vec3::new(1., 0., 1.);
                let side = Vec3::Y.cross(axis).normalize_or_zero() * axis.length().min(2.) * 0.12;
                let bow = 4. * travel * (1. - travel);
                at.translation = start.lerp(end, travel) + (side + Vec3::Y * 0.2) * bow;
                let tangent = axis + side * (4. - 8. * travel);
                let angle = (-tangent.z).atan2(tangent.x);
                at.rotation = Quat::from_rotation_y(angle) * Quat::from_rotation_x(-FRAC_PI_2);
                alpha = (travel * 3.).min(1.) * fade.powi(2);
                let length = (axis.length() * travel).min(MAX_TRAIL);
                Vec3::new((length * fade).max(0.001), 0.55 + 0.45 * fade, 1.)
            }
            Self::Sparks(size) => Vec3::splat((0.44 + 1.50 * (1. - (1. - t).powi(3))) * size),
            Self::Life { start, end } => {
                let arc = 4. * t * (1. - t);
                let side = Vec3::Y.cross(end - start).normalize_or_zero();
                at.translation = start.lerp(end, t) + (Vec3::Y * 0.44 + side * 0.32) * arc;
                alpha = (PI * t).sin().max(0.).sqrt();
                Vec3::splat(0.62 + arc * 0.48)
            }
        };
        alpha
    }
}

/// When one blow falls, and how it is told.
#[derive(Clone, Copy)]
pub(super) struct Blow {
    pub started: f32,
    pub duration: f32,
    /// First strike.
    pub first: bool,
    /// Whether this one is heard.
    pub cue: bool,
    /// Reduced motion: the ring alone, at once.
    pub still: bool,
}

pub(super) struct Painter<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub geometry: &'a [Handle<Mesh>; 4],
    pub materials: &'a mut Assets<StandardMaterial>,
    pub room: usize,
    pub speed: f32,
}

impl Painter<'_, '_, '_> {
    fn emit(&mut self, hit: Impact, point: Vec3, ink: Color) {
        if self.room == 0 {
            return;
        }
        self.room -= 1;
        let kind = match hit.shape {
            Shape::Ring => 0,
            Shape::Sweep { .. } => 1,
            Shape::Sparks(_) => 2,
            Shape::Life { .. } => 3,
        };
        let angle = if hit.first { -0.65 } else { 0.65 };
        self.commands.spawn((
            DuelStage,
            hit,
            Pickable::IGNORE,
            Mesh3d(self.geometry[kind].clone()),
            MeshMaterial3d(self.materials.add(StandardMaterial {
                base_color: ink.with_alpha(0.0),
                unlit: true,
                // A delayed spark must be invisible before its start and
                // fade completely at the end, even on dark table finishes.
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Transform {
                translation: raised(point),
                rotation: Quat::from_rotation_y(angle) * Quat::from_rotation_x(-FRAC_PI_2),
                ..default()
            },
        ));
    }

    /// One blow, from the striking card's middle to its target's. Cards come
    /// with their scale, a name plate without one.
    pub fn strike(&mut self, source: (Vec3, f32), target: (Vec3, Option<f32>), blow: Blow) {
        let Blow {
            started,
            duration,
            first,
            cue,
            still,
        } = blow;
        let on_a_print = filmed() && target.1.is_some();
        // Filmed, the blow runs from print to print and crosses neither.
        let (from, target) = if filmed() {
            between_the_prints(source, (target.0, target.1.unwrap_or(0.)))
        } else {
            (source.0, target.0)
        };
        let delay = if still {
            0.
        } else {
            let delay = APPROACH / self.speed;
            self.emit(
                Impact {
                    started,
                    duration: 2. * delay,
                    first,
                    cue: false,
                    shape: Shape::Sweep {
                        start: raised(from),
                        end: raised(target),
                    },
                },
                from,
                if first {
                    Color::srgb(1., 0.94, 0.68)
                } else {
                    Color::srgb(1., 0.68, 0.29)
                },
            );
            delay
        };
        if on_a_print {
            return;
        }
        self.emit(
            Impact {
                started: started + delay,
                duration: duration - delay,
                first,
                cue,
                shape: Shape::Ring,
            },
            target,
            impact_color(first),
        );
    }

    pub fn confirmed(
        &mut self,
        hits: Vec<Hit>,
        now: f32,
        locate: impl Fn(LineEnd) -> Option<Vec3>,
    ) {
        for hit in hits {
            if self.room == 0 {
                break;
            }
            let Some(point) = locate(hit.target) else {
                continue;
            };
            let started = now
                + if hit.combat {
                    APPROACH / self.speed
                } else {
                    0.
                };
            let energy = f32::from(hit.amount.min(12) as u8).sqrt();
            let ink = if hit.combat {
                Color::srgb(1., 0.52, 0.17)
            } else {
                Color::srgb(1., 0.22, 0.32)
            };
            self.emit(
                Impact {
                    started,
                    duration: 0.43 / self.speed,
                    cue: false,
                    first: false,
                    shape: Shape::Sparks(0.74 + energy * 0.18),
                },
                point,
                ink,
            );
            if let Some(end) = hit.heal.and_then(|id| locate(LineEnd::Seat(id))) {
                for delay in [0.035, 0.115, 0.195] {
                    self.emit(
                        Impact {
                            started: started + delay / self.speed,
                            duration: 0.57 / self.speed,
                            cue: false,
                            first: false,
                            shape: Shape::Life {
                                start: raised(point),
                                end: raised(end),
                            },
                        },
                        point,
                        Color::srgb(0.27, 1., 0.70),
                    );
                }
            }
        }
    }
}

/// The part of a stroke that lies between two cards: from the rim of the
/// print it leaves to the rim of the one it meets, each card given by its
/// middle and its scale. A scale of nothing is a place and no card.
fn between_the_prints((from, out): (Vec3, f32), (to, into): (Vec3, f32)) -> (Vec3, Vec3) {
    use baylee_client_core::layout::{CARD_HEIGHT, CARD_WIDTH};
    let rim = 0.5 * CARD_HEIGHT.hypot(CARD_WIDTH) + 0.08;
    let way = ((to - from) * Vec3::new(1., 0., 1.)).normalize_or_zero();
    (from + way * rim * out, to - way * rim * into)
}

fn raised(p: Vec3) -> Vec3 {
    // Both cards lift by up to 0.075 during reciprocal strikes. Keep the
    // flash clear of their opaque faces, including when both pulses overlap.
    Vec3::new(p.x, p.y.max(TABLE_Y) + 0.17, p.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_filmed_stroke_crosses_no_print() {
        let (from, to) = (Vec3::new(0., 0.1, 6.), Vec3::new(1., 0.1, -6.));
        let (start, end) = between_the_prints((from, 1.3), (to, 1.3));
        let half = 0.5 * 1.397 * 1.3;
        assert!(
            from.z - start.z > half && end.z - to.z > half,
            "{start} {end}"
        );
        let (_, plate) = between_the_prints((from, 1.), (to, 0.));
        assert!(
            (plate - to).length() < 1e-5,
            "a name plate is met in its middle"
        );
    }

    #[test]
    fn reciprocal_sweeps_part_then_arrive_at_the_exact_contact_points() {
        let start = Vec3::new(-1., 0.1, 5.);
        let end = Vec3::new(1., 0.2, -3.);
        let attack = Shape::Sweep { start, end };
        let block = Shape::Sweep {
            start: end,
            end: start,
        };
        let mut a = Transform::IDENTITY;
        let mut b = Transform::IDENTITY;
        assert!(attack.pose(&mut a, 0., false).abs() < f32::EPSILON);
        assert_eq!(a.translation, start);
        attack.pose(&mut a, 0.25, false);
        block.pose(&mut b, 0.25, false);
        assert!(a.translation.distance(b.translation) > 0.4);
        assert!(a.translation.y > end.y);
        assert!(a.scale.x <= MAX_TRAIL && a.rotation.is_finite());
        assert!(attack.pose(&mut a, 0.5, false) > 0.99);
        block.pose(&mut b, 0.5, false);
        assert!(a.translation.abs_diff_eq(end, 1e-5));
        assert!(b.translation.abs_diff_eq(start, 1e-5));
        assert!(attack.pose(&mut a, 1., false).abs() < f32::EPSILON);
        assert!(attack.pose(&mut b, 0.5, true).abs() < f32::EPSILON);
        let same = Shape::Sweep { start, end: start };
        same.pose(&mut a, 0.25, false);
        assert!(a.rotation.is_finite() && a.scale.is_finite());
    }

    #[test]
    fn life_arc_joins_its_exact_endpoints_and_disappears_under_reduced_motion() {
        let end = Vec3::new(7., 0., -3.);
        let link = Shape::Life {
            start: Vec3::ZERO,
            end,
        };
        let mut at = Transform::IDENTITY;
        link.pose(&mut at, 0., false);
        assert_eq!(at.translation, Vec3::ZERO);
        assert!(link.pose(&mut at, 0.5, false) > 0.99);
        assert!(at.translation.y > 0.4);
        link.pose(&mut at, 1., false);
        assert!(at.translation.abs_diff_eq(end, 1e-5));
        assert!(link.pose(&mut at, 0.5, true).abs() < f32::EPSILON);
        assert_eq!(sparks().count_vertices(), 27);
    }
}
