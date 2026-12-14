use super::*;
use baylee_world_protocol::{Back, Coat, Cuffs, Footwear, Legwear, Shoulders};

const MAX: i8 = Appearance::MAX_FULLNESS;
const HEIGHT: i8 = Appearance::MAX_HEIGHT;

fn models() -> impl Iterator<Item = Avatar> {
    let heroes = [People::Human, People::Dwarf, People::Elf, People::Catfolk].map(|people| {
        Avatar::player(Appearance {
            people,
            ..default()
        })
        .equipped(&[
            Item::Hood,
            Item::Pauldrons,
            Item::Boots,
            Item::Band,
            Item::Charm,
        ])
    });
    heroes
        .into_iter()
        .chain(NpcSpecies::ALL.into_iter().enumerate().map(|(i, species)| {
            Avatar::npc(default(), NpcRole::Warden).costumed(NpcCostume {
                species,
                coat: Coat::ALL[i % Coat::ALL.len()],
                head: Headdress::ALL[i % Headdress::ALL.len()],
                shoulders: Shoulders::ALL[i % Shoulders::ALL.len()],
                arms: Cuffs::ALL[i % Cuffs::ALL.len()],
                legs: Legwear::ALL[i % Legwear::ALL.len()],
                feet: Footwear::ALL[i % Footwear::ALL.len()],
                back: Back::ALL[i % Back::ALL.len()],
                ..default()
            })
        }))
}

#[test]
fn each_joint_scales_about_the_soles_including_equipment_and_flight_feathers() {
    for mut look in models() {
        for fullness in [-MAX, MAX] {
            look.appearance.fullness = fullness;
            look.appearance.physique = if fullness > 0 { 2 } else { 1 };
            let rest = Pose::sample(look, &ActorMotion::default(), 0., true);
            let mut scaled = look;
            scaled.appearance.height = if fullness > 0 { HEIGHT } else { -HEIGHT };
            let scale = scaled.appearance.stature();
            let fitted = Pose::sample(scaled, &ActorMotion::default(), 0., true);
            assert!((scaled.label_height() - scale * look.label_height()).abs() < 1e-5);
            for (joint, part) in look.parts() {
                let before = rest.at(joint);
                let after = fitted.at(joint);
                let mesh = part.mesh();
                let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                    panic!("missing part of outfit")
                };
                let mut lowest = f32::INFINITY;
                for &vertex in vertices {
                    let local = Vec3::from(vertex);
                    let at = after.transform_point(local);
                    assert!(at.distance(before.transform_point(local) * scale) < 1e-5);
                    lowest = lowest.min(at.y);
                    assert!(at.y < scaled.label_height(), "{:?} at {at}", look.costume);
                }
                if matches!(joint, Joint::Shoe(_)) {
                    assert!(lowest.abs() < 0.001, "sole at {lowest}");
                }
                if matches!(joint, Joint::Hem | Joint::Mantle) {
                    assert!(lowest > 0., "{:?} at {lowest}", look.costume);
                }
            }
        }
    }
}

#[test]
fn fullness_changes_waist_and_limbs_without_stretching_the_skeleton() {
    for look in models() {
        let pose = |fullness| {
            let mut shaped = look;
            shaped.appearance.fullness = fullness;
            Pose::sample(shaped, &ActorMotion::default(), 0., true)
        };
        let mut previous = pose(-MAX);
        for step in (1 - MAX)..=MAX {
            let next = pose(step);
            for joint in [
                Joint::Body,
                Joint::Hem,
                Joint::Head,
                Joint::Sleeve(0),
                Joint::Wrist(0),
                Joint::Thigh(1),
                Joint::Shin(1),
                Joint::Shoe(1),
                Joint::Mantle,
            ] {
                let a = previous.at(joint).scale;
                let b = next.at(joint).scale;
                assert!(b.x > a.x && (a.y - b.y).abs() < 1e-6);
            }
            let coat = next.at(Joint::Body);
            let hem = next.at(Joint::Hem);
            assert!(
                coat.transform_point(Vec3::Y * 0.07)
                    .distance(hem.translation)
                    < 1e-6
            );
            assert_eq!(next.at(Joint::Eyes), next.at(Joint::Head));
            previous = next;
        }
    }
}

#[test]
fn wide_hips_leave_room_for_the_hanging_bracers() {
    for mut avatar in models() {
        avatar.appearance.gender = Gender::Feminine;
        avatar.appearance.physique = 2;
        avatar.appearance.fullness = MAX;
        let pose = Pose::sample(avatar, &ActorMotion::default(), 0., true);
        let skirt = pose.at(Joint::Hem);
        let belt_radius = 0.18 * skirt.scale.x;
        for side in 0..2 {
            let wrist = pose.at(Joint::Wrist(side));
            let bracer = wrist.transform_point(Vec3::NEG_Y * 0.14);
            assert!(
                bracer.x.abs() - 0.06 * wrist.scale.x > belt_radius,
                "{:?}",
                avatar.costume
            );
        }
    }
}

#[test]
fn short_and_tall_characters_stay_connected_while_running() {
    for mut look in models() {
        for (height, fullness) in [(HEIGHT, -MAX), (-HEIGHT, MAX)] {
            look.appearance.height = height;
            look.appearance.fullness = fullness;
            check_stride(look);
        }
    }
}
