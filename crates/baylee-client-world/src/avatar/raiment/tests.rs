use baylee_world_protocol::{Appearance, Cuffs, Footwear, Legwear, NpcCostume, NpcRole, People};
use bevy::mesh::VertexAttributeValues::Float32x3;
use bevy::prelude::*;

use super::*;
use crate::{ActorMotion, avatar::Pose};

fn model(costume: NpcCostume) -> Avatar {
    Avatar::npc(Appearance::default(), NpcRole::Warden).costumed(costume)
}

fn garments(avatar: Avatar) -> Vec<(Joint, Sculpt)> {
    let mut palette = Palette::new(avatar.appearance);
    tint(&mut palette, avatar);
    let mut parts = Vec::new();
    dress(&mut parts, &palette, avatar);
    parts
}

fn same_piece(left: Sculpt, right: Sculpt) {
    let a = left.mesh();
    let b = right.mesh();
    assert_eq!(a.count_vertices(), b.count_vertices());
    for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_COLOR] {
        assert_eq!(a.attribute(attribute), b.attribute(attribute));
    }
}

#[test]
fn automatic_pieces_preserve_the_original_profession_and_equipment() {
    for shoulders in [Item::Pauldrons, Item::Mantle] {
        let avatar = model(default()).equipped(&[shoulders, Item::Band, Item::Boots, Item::Charm]);
        let palette = Palette::new(avatar.appearance);
        let p = &palette;
        let mantle = (shoulders == Item::Mantle).then(|| Mantle {
            dye: Paint::from([172, 75, 27]),
            fur: p.ivory,
            metal: p.gold,
            gem: p.jewel,
            sheen: 0.,
        });
        let parts = garments(avatar);
        assert_eq!(parts.len(), 13);
        for (joint, piece) in parts {
            let mut legacy = match joint {
                Joint::Body => {
                    let mut torso = outfit::tunic(p, avatar.role, avatar.worn, true);
                    if let Some(finish) = mantle {
                        finery::mantle(&mut torso, p, finish);
                    }
                    torso.fit_waist(Build::from(avatar.appearance));
                    torso
                }
                Joint::Hem => outfit::hem(p, avatar.role),
                Joint::Mantle => outfit::mantle(p, avatar.role, mantle),
                Joint::Sleeve(i) => {
                    let mut sleeve = limbs::sleeve(p, SIDES[i], avatar.role);
                    if mantle.is_none() {
                        finery::pauldron(&mut sleeve, p, SIDES[i], shoulders);
                    }
                    sleeve
                }
                Joint::Wrist(i) => limbs::wrist(p, SIDES[i], avatar.worn),
                Joint::Thigh(_) => limbs::trousers(p),
                Joint::Shin(i) => limbs::gaiter(p, SIDES[i], avatar.worn),
                Joint::Shoe(_) => limbs::shoe(p, avatar.worn),
                _ => panic!("unexpected garment joint"),
            };
            fit::garment(&mut legacy, joint, p.gender);
            same_piece(piece, legacy);
        }
    }
}

#[test]
fn explicit_pieces_override_equipment_in_their_own_slots() {
    let avatar = model(NpcCostume {
        shoulders: Shoulders::Bare,
        arms: Cuffs::Wraps,
        feet: Footwear::Turnshoes,
        back: Back::Bare,
        ..default()
    });
    for shoulders in [Item::Pauldrons, Item::Mantle] {
        let worn = garments(avatar.equipped(&[shoulders, Item::Boots, Item::Band]));
        assert_eq!(worn.len(), 12);
        // A finger ring remains visible past a fitted cuff.
        for ((_, left), (_, right)) in worn
            .into_iter()
            .zip(garments(avatar.equipped(&[Item::Band])))
        {
            same_piece(left, right);
        }
    }
}

#[test]
fn each_coat_has_distinct_indexed_geometry_with_finite_normals() {
    let mut cuts = Vec::new();
    for coat in Coat::ALL {
        let avatar = model(NpcCostume { coat, ..default() });
        let mut cut = Vec::new();
        for (joint, art) in garments(avatar) {
            if !matches!(joint, Joint::Body | Joint::Hem | Joint::Sleeve(_)) {
                continue;
            }
            let mesh = art.mesh();
            let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("missing coat positions")
            };
            let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!("missing coat normals")
            };
            assert!(
                mesh.indices()
                    .unwrap()
                    .iter()
                    .all(|index| index < points.len())
            );
            for (&point, &normal) in points.iter().zip(normals) {
                assert!(Vec3::from(point).is_finite());
                assert!(
                    Vec3::from(normal).is_normalized(),
                    "{coat:?} vertex {point:?} normal {normal:?}"
                );
            }
            cut.extend_from_slice(points);
        }
        assert!(cut.len() < 7_000, "{coat:?} {} vertices", cut.len());
        assert!(!cuts.contains(&cut), "{coat:?} repeats an earlier cut");
        cuts.push(cut);
    }
}

#[test]
fn tassets_leave_a_long_central_tabard_clear_of_the_outer_plates() {
    let avatar = model(NpcCostume {
        coat: Coat::Cathedral,
        legs: Legwear::Tassets,
        ..default()
    });
    let (_, hem) = garments(avatar)
        .into_iter()
        .find(|(joint, _)| matches!(joint, Joint::Hem))
        .unwrap();
    let mesh = hem.mesh();
    let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("missing tabard")
    };
    assert!(vertices.iter().any(|[_, y, _]| *y < -0.42));
    assert!(
        vertices
            .iter()
            .all(|[x, y, _]| *y > -0.21 || x.abs() < 0.09)
    );
}

#[test]
fn robe_hems_and_long_back_drapes_clear_the_ground_on_short_bodies() {
    for (people, species) in [
        (People::Dwarf, NpcSpecies::Base),
        (People::Human, NpcSpecies::Goblin),
    ] {
        for back in [Back::Cape, Back::Pelt, Back::Pennant] {
            let mut avatar = model(NpcCostume {
                coat: Coat::Astral,
                species,
                back,
                ..default()
            });
            avatar.appearance.people = people;
            let pose = Pose::sample(avatar, &ActorMotion::default(), 0., true);
            for (joint, art) in garments(avatar) {
                if !matches!(joint, Joint::Hem | Joint::Mantle) {
                    continue;
                }
                let mesh = art.mesh();
                let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                    panic!("missing hanging cloth")
                };
                let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                    panic!("missing drape normals")
                };
                assert!(
                    normals.iter().all(|&n| Vec3::from(n).is_normalized()),
                    "{back:?}"
                );
                for &point in vertices {
                    let world = pose.at(joint).transform_point(Vec3::from(point));
                    assert!(world.y > 0.01, "{species:?} {back:?}: {world}");
                }
            }
        }
    }
}

#[test]
fn automatic_on_wings_and_explicit_bare_suppress_the_cape() {
    for (species, back, expected) in [
        (NpcSpecies::Base, Back::Auto, 1),
        (NpcSpecies::Base, Back::Bare, 0),
        (NpcSpecies::Angel, Back::Auto, 0),
        (NpcSpecies::Angel, Back::Pennant, 1),
    ] {
        let look = model(NpcCostume {
            species,
            back,
            ..default()
        })
        .equipped(&[Item::Mantle]);
        let count = garments(look)
            .iter()
            .filter(|(joint, _)| matches!(joint, Joint::Mantle))
            .count();
        assert_eq!(count, expected);
    }
}

#[test]
fn textile_and_fitting_colours_are_independent() {
    let mut textiles = Vec::new();
    let mut metals = Vec::new();
    let base = Palette::new(default());
    for dye in Dye::ALL {
        let mut p = Palette::new(default());
        tint(&mut p, model(NpcCostume { dye, ..default() }));
        assert_eq!(
            p.gold.linear().map(f32::to_bits),
            base.gold.linear().map(f32::to_bits)
        );
        assert_eq!(
            p.skin.linear().map(f32::to_bits),
            base.skin.linear().map(f32::to_bits)
        );
        assert!(!textiles.contains(&p.cloth.linear()));
        textiles.push(p.cloth.linear());
    }
    for trim in Trim::ALL {
        let mut p = Palette::new(default());
        tint(&mut p, model(NpcCostume { trim, ..default() }));
        assert_eq!(
            p.cloth.linear().map(f32::to_bits),
            base.cloth.linear().map(f32::to_bits)
        );
        assert!(!metals.contains(&p.gold.linear()));
        metals.push(p.gold.linear());
    }
}

#[test]
#[allow(
    clippy::float_cmp,
    reason = "the vertices an item leaves alone are the same numbers, exactly"
)]
fn wearable_models_change_cut_even_before_the_rig_scales_them() {
    use baylee_world_protocol::Gender;

    // Compare each added layer in joint space. Comparing the dressed
    // character alone would pass even with identical jewellery and armour.
    for item in Item::ALL
        .into_iter()
        .filter(|item| item.model() == Some(*item))
    {
        let added = |gender| {
            let actor = Avatar::player(Appearance {
                gender,
                ..default()
            });
            let positions = |look: Avatar| {
                let (_, part) = look
                    .parts()
                    .into_iter()
                    .find(|(joint, _)| {
                        matches!(
                            (item, joint),
                            (Item::Crown | Item::Hood, Joint::Head)
                                | (Item::Charm | Item::Mantle, Joint::Body)
                                | (Item::Pauldrons, Joint::Sleeve(0))
                                | (Item::Band, Joint::Wrist(1))
                                | (Item::Boots, Joint::Shoe(0))
                        )
                    })
                    .expect("wearable model needs a joint");
                let mesh = part.mesh();
                let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                    panic!("no geometry for {item:?}");
                };
                points.clone()
            };
            let bare = positions(actor);
            let dressed = positions(actor.equipped(&[item]));
            let start = bare
                .iter()
                .zip(&dressed)
                .take_while(|(a, b)| a == b)
                .count();
            let suffix = bare[start..]
                .iter()
                .rev()
                .zip(dressed[start..].iter().rev())
                .take_while(|(a, b)| a == b)
                .count();
            dressed[start..dressed.len() - suffix].to_vec()
        };
        let masculine = added(Gender::Masculine);
        let feminine = added(Gender::Feminine);
        assert!(!masculine.is_empty() && !feminine.is_empty(), "{item:?}");
        assert_ne!(masculine, feminine, "{item:?}");
    }
}
