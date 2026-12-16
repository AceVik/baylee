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
                jaw(mesh, p);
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
                let start = if row < 2 {
                    0.5
                } else {
                    6.7 * (1. + 0.19 * p.sculpt.mouth_width)
                };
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
    let mouth = 1. + 0.19 * p.sculpt.mouth_width;
    let nose = 1. + 0.24 * p.sculpt.nose_width;
    // Keep the parting between the nose and the upper lip. The ends
    // move with the corners of the mouth, independently of the bridge.
    let rise = 0.18 * p.sculpt.lip_fullness - 0.54 * p.sculpt.nose_length;
    let arch = 0.23 * p.sculpt.lip_fullness;
    for side in SIDES {
        let root = face::surface(p, side * 0.26 * nose, -10.51 + rise);
        let corner = face::surface(p, 7.1 * side * mouth, -12.7 + arch);
        let (curl, tip) = if curled {
            let shift = vec3(corner.x - 7.1 * side, arch, 0.38 * p.sculpt.cheekbones);
            (
                vec3(15. * side, -11., 20.18) + shift,
                vec3(15.7 * side, -9.1, 19.8) + shift,
            )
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
                (root - Vec3::Z * 0.48, 0.18),
                (root + vec3(1.47 * side * nose, -0.51, 0.94 + arch), 1.32),
                (
                    root + vec3(4.2 * side * mouth, -0.93 - 0.5 * rise, 1.09 + arch),
                    1.68,
                ),
                (corner + Vec3::Z * 1.8, 2.03),
                (corner + vec3(2.7 * side, -1.65, 1.41), 1.23),
                (curl, 0.67),
                (tip, 0.09),
            ],
        );
    }
}

/// A continuous undercoat grows out of the jaw. Sample the same curved
/// surface for the visible locks so they stay attached on a narrow elf
/// face and can cross each other without opening gaps down to the skin.
fn jaw(mesh: &mut Sculpt, p: &Palette) {
    let goatee = p.beard == 4;
    let (length, breadth, depth) = match p.beard {
        4 => (13., 6.1, 4.1),
        5 => (6., 14.8, 7.6),
        _ => (15.8, 16., 9.4),
    };
    let bottom = p.sculpt.chin_y(-19. - length);
    let breadth = breadth * p.sculpt.width_scale(-18.);
    let point = |angle: f32, t: f32| {
        let (side, front) = angle.sin_cos();
        let lift = if goatee { 0.6 } else { 11.6 };
        let line = -16.23 + lift * side * side + 0.38 * (angle * 8.).cos()
            - 0.44 * p.sculpt.lip_fullness * front.max(0.).powi(4);
        let span = if goatee {
            5.6 * (1. + 0.19 * p.sculpt.mouth_width)
        } else {
            face::width(p, line, 14.5 + 5.5 * side * side)
        };
        let root = face::surface(p, side * span * 0.96, line);
        let root_z = if goatee {
            15. + front * 3.2
        } else if front > 0. {
            root.z - 0.87
        } else {
            4.7 + 4.2 * front
        };
        let bend = (6.2 * t + angle.sin()).sin();
        let grain = (angle * 13. + 0.86 * bend).cos() + 0.48 * (angle * 7. - 4. * t).sin();
        let flare = (t * std::f32::consts::PI).sin();
        let gather = 1. - 0.69 * t.powi(3);
        let body = (t * 3.4).min(1.);
        let width = span * 0.96 + (breadth - span * 0.96) * body;
        let radius = width * gather + flare * (1.1 + 0.57 * grain);
        let centre = 21. - depth + (depth + 0.18 * length) * t.powi(2);
        let z = centre + front * (depth * gather + flare * (1.27 + 0.44 * grain));
        let end = bottom + 1.74 * side * side + 0.72 * grain;
        let position = vec3(
            side * radius + flare * bend * 0.54,
            root.y + (end - root.y) * t,
            root_z + (z - root_z) * body,
        );
        (position, 0.54 + 0.33 * flare + 0.18 * grain)
    };
    let rows = [1., 0.89, 0.74, 0.56, 0.39, 0.26, 0.12, 0.];
    mesh.painted_rings(
        40,
        rows.len(),
        vec3(0., bottom - 0.5, 21. + 0.18 * length),
        vec3(0., -15., 11.),
        p.hair.tone(0.46),
        |i, a| {
            let (at, light) = point(a, rows[i]);
            (at, p.hair.tone(light))
        },
    );

    // Stagger the partings and vary the bend so only a few loose points
    // extend past the rounded silhouette of the undercoat.
    for (i, angle) in [
        -1.4_f32, -1.08, -0.83, -0.54, -0.27, -0.055, 0.17, 0.46, 0.68, 0.92, 1.21, 1.47,
    ]
    .into_iter()
    .enumerate()
    {
        let phase = i as f32 * 2.41;
        let sweep = 0.12 * phase.sin() - 0.16 * angle;
        let radius = (1.72 + 0.54 * phase.cos()) * if goatee { 0.49 } else { 1. };
        let start = 0.07 + 0.12 * (phase + 0.85).cos().abs();
        let end = 0.81 + 0.18 * (phase + 0.41).sin();
        let outside = vec3(angle.sin(), 0., angle.cos());
        let path = |f: f32, offset: f32| {
            let t = start + (end - start) * f;
            let wave = 0.097 * (phase + f * 5.9).sin();
            point(angle + sweep * f + wave, t).0 + outside * (radius * offset)
        };
        mesh.lock(
            p.hair.tone(0.87 + 0.15 * phase.cos()),
            0.64,
            &[
                (path(0., -0.78), 0.15),
                (path(0.24, -0.24), radius * 0.82),
                (path(0.56, -0.16), radius),
                (path(0.81, 0.18), radius * 0.68),
                (path(1., 0.19) - Vec3::Y * (0.15 * length), 0.13),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::{Avatar, Joint};
    use baylee_world_protocol::{Appearance, Headdress, NpcCostume, NpcRole};
    use bevy::mesh::VertexAttributeValues::Float32x3;

    #[test]
    fn curled_moustache_follows_both_mouth_corners() {
        let tips = |width| {
            let mut appearance = Appearance {
                people: People::Human,
                beard: 3,
                ..default()
            };
            appearance.sculpt[10] = width;
            let mut m = Sculpt::default();
            moustache(&mut m, &Palette::new(appearance));
            let mesh = m.mesh();
            let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("missing moustache");
            };
            SIDES.map(|s| points.iter().map(|pos| s * pos[0]).fold(0., f32::max))
        };
        let narrow = tips(-Appearance::MAX_SCULPT);
        let wide = tips(Appearance::MAX_SCULPT);
        for (start, end) in narrow.into_iter().zip(wide) {
            assert!(end - start > 0.02);
        }
    }

    #[test]
    fn cheek_and_chin_attachments_follow_the_sculpt_at_both_limits() {
        let profile = |people, style, value| {
            let p = Palette::new(Appearance {
                people,
                beard: style,
                sculpt: [value; 12],
                ..default()
            });
            let mut m = Sculpt::default();
            if p.feline {
                super::super::muzzle(&mut m, &p);
            } else {
                beard(&mut m, &p);
            }
            let mesh = m.mesh();
            let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("missing attachment");
            };
            let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!("missing attachment normals");
            };
            assert!(normals.iter().all(|n| Vec3::from(*n).is_normalized()));
            let lowest = points
                .iter()
                .map(|pos| pos[1])
                .fold(f32::INFINITY, f32::min);
            (points.len(), lowest)
        };
        for (people, style) in [
            (People::Dwarf, 0),
            (People::Elf, 4),
            (People::Human, 5),
            (People::Elf, 6),
            (People::Human, 7),
            (People::Catfolk, 0),
        ] {
            let short = profile(people, style, -Appearance::MAX_SCULPT);
            let plain = profile(people, style, 0);
            let long = profile(people, style, Appearance::MAX_SCULPT);
            assert_eq!(short.0, plain.0);
            assert_eq!(long.0, plain.0);
            assert!(short.1 > plain.1 && plain.1 > long.1, "{people:?}/{style}");
        }
    }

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
