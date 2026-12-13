//! A single fan mesh draws all the splinters from one hit. Small beads of
//! light follow a raised arc back to the controller of a lifelink source.
use super::{DuelStage, Impact, TABLE_Y, hits::Hit, impact_color};
use baylee_client_core::combat::LineEnd;
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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
        meshes.add(Annulus::new(0.30, 0.34)),
        meshes.add(Rectangle::new(1.0, 1.0)),
        meshes.add(sparks()),
        meshes.add(Circle::new(0.074)),
    ]
}

#[derive(Clone, Copy)]
pub(super) enum Shape {
    Ring,
    Slash,
    Sparks(f32),
    Life { start: Vec3, end: Vec3 },
}

impl Shape {
    pub(super) fn pose(self, at: &mut Transform, t: f32, still: bool) -> f32 {
        let mut alpha = (1. - t).powi(2) * 0.85;
        let grow = 0.4 + t * 1.2;
        at.scale = match self {
            Self::Slash if still => Vec3::new(1.25, 0.04, 1.),
            Self::Ring if still => Vec3::ONE,
            Self::Ring => Vec3::splat(grow),
            Self::Slash => Vec3::new(grow * 1.25, 0.045 * (1. - t), 1.),
            Self::Sparks(_) | Self::Life { .. } if still => return 0.,
            Self::Sparks(size) => Vec3::splat((0.23 + 1.23 * (1. - (1. - t).powi(3))) * size),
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
            Shape::Slash => 1,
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
                alpha_mode: if kind >= 2 {
                    AlphaMode::Add
                } else {
                    AlphaMode::Blend
                },
                ..default()
            })),
            Transform {
                translation: raised(point),
                rotation: Quat::from_rotation_y(angle) * Quat::from_rotation_x(-FRAC_PI_2),
                ..default()
            },
        ));
    }

    pub fn strike(&mut self, target: Vec3, started: f32, duration: f32, first: bool, cue: bool) {
        for shape in [Shape::Ring, Shape::Slash] {
            self.emit(
                Impact {
                    started,
                    duration,
                    first,
                    cue: cue && matches!(shape, Shape::Ring),
                    shape,
                },
                target,
                impact_color(first),
            );
        }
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
            let started = now + if hit.combat { 0.08 / self.speed } else { 0. };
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

fn raised(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.y.max(TABLE_Y) + 0.055, p.z)
}

#[cfg(test)]
mod tests {
    use super::*;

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
