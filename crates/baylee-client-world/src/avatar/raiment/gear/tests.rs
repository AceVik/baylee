use super::*;
use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};

fn checked(part: Sculpt) -> Vec<[f32; 3]> {
    let mesh = part.mesh();
    let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("missing positions")
    };
    let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
        panic!("missing normals")
    };
    let Some(Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
        panic!("missing vertex paint")
    };
    assert!(!vertices.is_empty());
    assert!(mesh.indices().unwrap().iter().all(|i| i < vertices.len()));
    assert_eq!(vertices.len(), colors.len());
    assert_eq!(vertices.len(), normals.len());
    for (point, normal) in vertices.iter().zip(normals) {
        assert!(Vec3::from(*point).is_finite());
        assert!(
            Vec3::from(*normal).is_normalized(),
            "{point:?} has {normal:?}"
        );
    }
    assert!(colors.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
    vertices.clone()
}

fn distinct<T: std::fmt::Debug + Copy>(items: &[T], mut make: impl FnMut(T) -> Sculpt) {
    let mut previous = Vec::new();
    for &item in items {
        let surface = checked(make(item));
        assert!(
            !previous.contains(&surface),
            "duplicate geometry for {item:?}"
        );
        previous.push(surface);
    }
}

#[test]
fn each_option_changes_the_shape_and_retains_lit_geometry() {
    let mut actor = Avatar::player(default());
    let p = Palette::new(actor.appearance);
    for species in [NpcSpecies::Base, NpcSpecies::Hawk] {
        actor.costume.species = species;
        // Auto and Bare have no extra mesh.
        distinct(&Headdress::ALL[2..], |item| {
            let mut m = Sculpt::default();
            actor.costume.head = item;
            hat(&mut m, &p, actor);
            m
        });
    }
    for side in SIDES {
        distinct(&Shoulders::ALL[2..], |item| {
            let mut m = Sculpt::default();
            actor.costume.shoulders = item;
            collar(&mut m, &p, actor);
            shoulders(&mut m, &p, actor, side);
            m
        });
        distinct(&Cuffs::ALL, |item| {
            actor.costume.arms = item;
            wrist(&p, actor, side)
        });
        distinct(&Legwear::ALL, |item| {
            actor.costume.legs = item;
            thigh(&p, actor, side)
        });
        distinct(&Footwear::ALL, |item| {
            actor.costume.feet = item;
            shoe(&p, actor, side)
        });
    }
}

#[test]
fn equipped_band_encircles_only_the_fourth_finger_with_every_cuff() {
    let mut actor = Avatar::player(default());
    let p = Palette::new(actor.appearance);
    for kind in Cuffs::ALL {
        actor.costume.arms = kind;
        let equipped = actor.equipped(&[baylee_world_protocol::Item::Band]);
        assert_eq!(
            checked(wrist(&p, actor, -1.)),
            checked(wrist(&p, equipped, -1.))
        );
        let plain = checked(wrist(&p, actor, 1.));
        let worn = checked(wrist(&p, equipped, 1.));
        // The entire bracer, glove, thumb and all four fingers are
        // unchanged. Jewellery is inserted at the ring finger's knuckle.
        let start = plain
            .iter()
            .zip(&worn)
            .take_while(|(a, b)| a.map(f32::to_bits) == b.map(f32::to_bits))
            .count();
        let end = start + worn.len() - plain.len();
        assert!(end > start);
        assert_eq!(&plain[start..], &worn[end..]);
        let band = &worn[start..end];
        assert!(
            band.iter()
                .all(|&[_, y, z]| (-0.27..-0.234).contains(&y) && (-0.026..0.008).contains(&z)),
            "{kind:?}"
        );
        let axis = vec3(0.0089, -0.2536, -0.0089);
        // Check the shank extends on both sides of the digit in X and Z.
        for direction in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            assert!(
                band.iter()
                    .any(|&v| (Vec3::from(v) - axis).dot(direction) > 0.013)
            );
        }
    }
}

#[test]
fn ankle_pairs_keep_the_planted_sole_even_with_greaves() {
    let mut actor = Avatar::player(default());
    let p = Palette::new(actor.appearance);
    for side in SIDES {
        for feet in Footwear::ALL {
            actor.costume.feet = feet;
            let foot = checked(shoe(&p, actor, side));
            let ground = foot.iter().map(|pos| pos[1]).fold(f32::INFINITY, f32::min);
            assert!((ground + 0.1).abs() < 0.0001, "{feet:?}: {ground}");
            for &[_, y, z] in &foot {
                if y < -0.095 {
                    assert!((-0.101..0.221).contains(&z), "{feet:?}: {z}");
                }
            }
            for legs in Legwear::ALL {
                actor.costume.legs = legs;
                let calf = checked(shin(&p, actor, side));
                assert!(calf.iter().any(|point| point[1] < -0.35));
                assert!(calf.iter().any(|point| point[1] >= 0.));
            }
        }
    }
}
