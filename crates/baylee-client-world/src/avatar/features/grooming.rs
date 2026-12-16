//! Facial hair follows the sculpted cheek at its roots. The locks below
//! the chin taper independently of the face and catch light across each curl.

use super::{Palette, People, SIDES, Sculpt, braids};
use crate::avatar::face;
use baylee_world_protocol::Gender;
use bevy::prelude::*;

/// Blend on the skull itself. In particular there is no second surface
/// almost coincident with the cheek when seen from the world camera.
pub(in crate::avatar) fn stubble(p: &Palette, x: f32, y: f32) -> f32 {
    if p.gender == Gender::Feminine || p.feline {
        return 0.;
    }
    let amount = match p.beard {
        0 if p.people == People::Human => 0.39,
        2 => 0.72,
        5..=7 => 0.86,
        _ => return 0.,
    };
    let cheek = ((-y - 11. + 0.24 * x.abs()) / 6.).clamp(0., 1.);
    let grain = (13.7 * x + 23.7 * y).sin() * 0.07;
    cheek * (amount + grain)
}

pub(in crate::avatar) fn beard(mesh: &mut Sculpt, p: &Palette) {
    match p.beard {
        0 if p.people == People::Dwarf => braids(mesh, p),
        2 => whiskers(mesh, p),
        3..=6 => {
            moustache(mesh, p);
            if p.beard >= 4 {
                chin(mesh, p);
            }
            if p.beard >= 5 {
                cheeks(mesh, p);
            }
        }
        7 => braids(mesh, p),
        _ => {}
    }
}

fn whiskers(mesh: &mut Sculpt, p: &Palette) {
    // Short, tapered strokes. The dark roots pick up the vertex wash,
    // the brighter tips catch the light when the head turns.
    for side in SIDES {
        for row in 0..4_u8 {
            let y = -18.9 + 1.96 * f32::from(row);
            for col in 0..8_u8 {
                let t = (f32::from(col) + 0.47 * f32::from(row % 2)) / 8.;
                let start = if row < 2 { 0.5 } else { 6.7 };
                let x = side * (start + (face::width(p, y, 11.) - start) * t);
                let jitter = (y * 17. + x * 7.3).sin();
                let root = face::surface(p, x, y + jitter * 0.54) + Vec3::Z * 0.16;
                mesh.painted_panel(1, |f| {
                    let middle = root + vec3(-0.15 * side, -0.56 + 0.16 * jitter, 0.29) * f;
                    let width = Vec3::X * (0.13 - f * 0.11);
                    let shade = p.hair.tone(0.39 + 0.72 * f + 0.23 * jitter);
                    [(middle - width, shade), (middle + width, shade)]
                });
            }
        }
    }
}

fn moustache(mesh: &mut Sculpt, p: &Palette) {
    let curled = p.beard == 3;
    for side in SIDES {
        let root = face::surface(p, side, -10.51);
        let corner = face::surface(p, 7.1 * side, -12.7);
        let (curl, tip) = if curled {
            (vec3(15. * side, -11., 20.18), vec3(15.7 * side, -9.1, 19.8))
        } else {
            (
                corner + vec3(3.4 * side, -3.1, 1.),
                corner + vec3(3.2 * side, -5.3, 0.6),
            )
        };
        mesh.lock(
            p.hair,
            0.83,
            &[
                (root + Vec3::Z * 0.33, 1.03),
                (root + vec3(2.2 * side, -0.36, 1.1), 1.48),
                (corner + Vec3::Z * 1.8, 1.93),
                (corner + vec3(2.7 * side, -1.65, 1.41), 1.23),
                (curl, 0.67),
                (tip, 0.09),
            ],
        );
    }
}

fn chin(mesh: &mut Sculpt, p: &Palette) {
    let (width, length) = match p.beard {
        4 => (5.4, 12.6),
        5 => (8.3, 6.8),
        _ => (9.4, 18.5),
    };
    for i in -3_i8..=3 {
        let t = f32::from(i) / 3.;
        let x = t * width;
        let y = -16.9 + 0.51 * (t * 6.3).cos();
        let root = face::surface(p, x, y);
        let fall = length * (1. - 0.37 * t.abs()) + 0.68 * (13. * t).sin();
        let radius = width * 0.31;
        let tip = vec3(x * 0.68, -20. - fall, 19.2 + 0.35 * fall - 1.83 * t * t);
        mesh.lock(
            p.hair.tone(0.83 + 0.17 * (8. * t).cos()),
            1.22,
            &[
                (root - Vec3::Z * 0.36, radius * 0.51),
                (root + vec3(0., -2.94, 0.5), radius),
                (root.lerp(tip, 0.69) + Vec3::Z * 1.3, radius * 0.87),
                (tip, 0.14),
            ],
        );
    }
}

fn cheeks(mesh: &mut Sculpt, p: &Palette) {
    for side in SIDES {
        for i in 0..4_u8 {
            let t = f32::from(i) / 3.;
            let y = -14.9 + 9.2 * t;
            let x = side * face::width(p, y, 15.6 + 4.4 * t) * (0.48 + 0.43 * t);
            let root = face::surface(p, x, y);
            let jaw = face::surface(
                p,
                face::width(p, -18., 12.9) * side * (0.5 + 0.43 * t),
                -18.,
            );
            let length = if p.beard == 6 { 15.3 } else { 6.9 };
            let tip = vec3(
                side * (4.8 + 5.2 * t),
                -19. - length + t * 5.,
                21.8 - t * 4.,
            );
            mesh.lock(
                p.hair.tone(0.69 + 0.35 * t),
                0.88,
                &[
                    (root, 1.56),
                    (root.lerp(jaw, 0.54) + vec3(side, 0., 0.97), 2.58),
                    (jaw + Vec3::Z, 2.83),
                    (jaw.lerp(tip, 0.61) + Vec3::Z * 1.6, 2.56),
                    (tip, 0.18),
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::{Avatar, Joint};
    use baylee_world_protocol::{Appearance, Headdress, NpcCostume, NpcRole};
    use bevy::mesh::VertexAttributeValues::Float32x3;

    #[test]
    fn cuts_follow_the_jaw_within_the_original_braid_budget() {
        for people in [People::Human, People::Dwarf, People::Elf] {
            for face in 0..Appearance::FACES {
                let mut silhouettes = Vec::new();
                for style in 2..Appearance::BEARDS {
                    let p = Palette::new(Appearance {
                        people,
                        face,
                        beard: style,
                        ..default()
                    });
                    let mut sculpt = Sculpt::default();
                    beard(&mut sculpt, &p);
                    let mesh = sculpt.mesh();
                    let triangles = mesh.indices().unwrap().len() / 3;
                    assert!((1..=1900).contains(&triangles), "{style}: {triangles}");
                    let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                        panic!("missing normal");
                    };
                    assert!(
                        normals.iter().all(|n| Vec3::from(*n).is_normalized()),
                        "{people:?}/{face}/{style}"
                    );
                    let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                        panic!("missing positions");
                    };
                    assert!(!silhouettes.contains(points), "{people:?}/{face}/{style}");
                    silhouettes.push(points.clone());
                }
            }
        }
    }

    #[test]
    fn visor_and_half_mask_cover_the_whole_beard_until_removed() {
        let head = |style, head| {
            let actor = Avatar::npc(
                Appearance {
                    beard: style,
                    people: People::Dwarf,
                    ..default()
                },
                NpcRole::Enemy,
            )
            .costumed(NpcCostume { head, ..default() });
            let (_, mesh) = actor
                .parts()
                .into_iter()
                .find(|(joint, _)| matches!(joint, Joint::Head))
                .unwrap();
            mesh.mesh()
        };
        for hat in [Headdress::GreatHelm, Headdress::Auto] {
            let clean = head(1, hat);
            let braided = head(7, hat);
            for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_COLOR] {
                assert_eq!(clean.attribute(attribute), braided.attribute(attribute));
            }
        }
        let visible = |style| head(style, Headdress::Bare).count_vertices();
        assert_eq!(visible(0), visible(7));
        assert!(visible(7) > visible(1));
    }
}
