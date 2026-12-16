//! Eye visibility across faces, measured from the front of the editor portrait.

use crate::avatar::{Avatar, Palette, SIDES, lineage};
use baylee_world_protocol::{Appearance, Gender, NpcCostume, NpcRole, NpcSpecies, People};
use bevy::mesh::{Indices, VertexAttributeValues::Float32x3};
use bevy::prelude::*;

/// Depth at one point of an orthographic portrait looking along -Z.
/// Check the surfaces, since a pupil behind a brow still has valid bounds.
fn front(mesh: &Mesh, probe: Vec2) -> f32 {
    let Some(Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("no positions");
    };
    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("no indices");
    };
    let mut depth = f32::NEG_INFINITY;
    for &[a, b, c] in indices.as_chunks::<3>().0 {
        let [first, second, third] = [a, b, c].map(|i| Vec3::from(positions[i as usize]));
        let across = second - first;
        let up = third - first;
        let area = across.truncate().perp_dot(up.truncate());
        if area <= 0. {
            continue;
        }
        let offset = probe - first.truncate();
        let width = offset.perp_dot(up.truncate()) / area;
        let height = across.truncate().perp_dot(offset) / area;
        if width >= 0. && height >= 0. && width + height <= 1. {
            depth = depth.max(first.z + across.z * width + up.z * height);
        }
    }
    assert!(depth.is_finite(), "no surface at {probe}");
    depth
}

#[test]
fn both_hero_profiles_keep_the_whites_and_pupils_visible() {
    for people in [People::Human, People::Dwarf, People::Catfolk, People::Elf] {
        for gender in [Gender::Masculine, Gender::Feminine] {
            for face in 0..Appearance::FACES {
                let appearance = Appearance {
                    people,
                    gender,
                    face,
                    ..default()
                };
                let (skull, eyes) =
                    lineage::head(&Palette::new(appearance), Avatar::player(appearance));
                let (skull, eyes) = (skull.mesh(), eyes.mesh());
                for side in SIDES {
                    for x in [0.055, 0.081, 0.109] {
                        let probe = vec2(side * x, 0.);
                        assert!(
                            front(&eyes, probe) > front(&skull, probe),
                            "{people:?} {gender:?}, face {face}, probe {probe}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn pupils_stay_visible_for_combined_sculpt_extremes() {
    const LOW: i8 = -Appearance::MAX_SCULPT;
    const HIGH: i8 = Appearance::MAX_SCULPT;
    let mut crowded = [HIGH; 12];
    crowded[0] = LOW; // Narrow face around large eyes.
    crowded[5] = LOW; // Bring the eyes close to a broad nose.
    crowded[7] = LOW; // Lower the brow as far as the editor allows.
    for sculpt in [[LOW; 12], [HIGH; 12], crowded, crowded.map(|value| -value)] {
        for people in [People::Human, People::Dwarf, People::Catfolk, People::Elf] {
            for gender in [Gender::Masculine, Gender::Feminine] {
                for face in 0..Appearance::FACES {
                    let look = Appearance {
                        sculpt,
                        people,
                        gender,
                        face,
                        ..default()
                    };
                    let palette = Palette::new(look);
                    let (skull, eyes) = lineage::head(&palette, Avatar::player(look));
                    let (skull, eyes) = (skull.mesh(), eyes.mesh());
                    for side in SIDES {
                        let x = side * (8.22 + palette.sculpt.eye_offset()) * 0.01;
                        let probe = vec2(x, 0.);
                        assert!(
                            front(&eyes, probe) > front(&skull, probe),
                            "{people:?}/{gender:?}, face {face}, {sculpt:?}, {probe}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn aging_changes_the_silhouette_without_hiding_either_pupil() {
    for people in [
        People::Human,
        People::Elf,
        People::Dwarf,
        People::Catfolk,
        People::Foxfolk,
        People::Riverfolk,
        People::Stoneborn,
    ] {
        for gender in [Gender::Masculine, Gender::Feminine] {
            let look = Appearance {
                people,
                gender,
                face: 5,
                ..default()
            };
            let mut palette = Palette::new(look);
            let mut last = None;
            for age in [0., 0.19, 0.5, 1.] {
                palette.age = age;
                let (skull, eyes) = lineage::head(&palette, Avatar::player(look));
                let (skull, eyes) = (skull.mesh(), eyes.mesh());
                for mesh in [&skull, &eyes] {
                    let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                        panic!("missing face normals");
                    };
                    assert!(
                        normals.iter().all(|n| Vec3::from(*n).is_normalized()),
                        "{people:?}/{gender:?}, age {age}"
                    );
                }
                for side in SIDES {
                    let probe = vec2(0.081 * side, 0.);
                    assert!(front(&eyes, probe) > front(&skull, probe));
                }
                // Sample below the cheek in sculpting space. Whisker pads
                // and guard hairs can cover this landmark on furred heads.
                let cheek = crate::avatar::face::width(&palette, -14., 15.);
                if let Some(depth) = last {
                    assert!(f32::abs(cheek - depth) > 1e-6, "{people:?}, age {age}");
                }
                last = Some(cheek);
            }
        }
    }
}

#[test]
fn neither_socket_is_hidden_by_a_brow_or_muzzle() {
    use NpcSpecies::{Angel, Demon, Dryad, Hawk, Owl, Raven, Satyr};
    for species in NpcSpecies::ALL.into_iter().skip(1) {
        let centre = match species {
            Raven | Hawk => 0.15,
            Owl => 0.12,
            Satyr | Angel | Demon | Dryad => 0.083,
            _ => 0.102,
        };
        for face in 0..Appearance::FACES {
            let appearance = Appearance { face, ..default() };
            let look = Avatar::npc(appearance, NpcRole::Villager).costumed(NpcCostume {
                species,
                ..default()
            });
            let mut palette = Palette::new(look.appearance);
            lineage::palette(&mut palette, look);
            let (skull, eyes) = lineage::head(&palette, look);
            let (skull, eyes) = (skull.mesh(), eyes.mesh());
            for side in SIDES {
                let probe = vec2(side * centre, 0.002);
                assert!(
                    front(&eyes, probe) > front(&skull, probe),
                    "{species:?}, face {face}, side {side}"
                );
            }
        }
    }
}
