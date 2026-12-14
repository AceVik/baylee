mod sight;

use super::{Avatar, Joint, Palette, Species, append, head, palette};
use crate::{ActorMotion, avatar::motion::Pose};
use baylee_world_protocol::{Appearance, NpcCostume, NpcRole, People};
use bevy::mesh::VertexAttributeValues::Float32x3;
use bevy::prelude::*;

fn actor(species: Species) -> Avatar {
    Avatar::npc(
        Appearance {
            people: People::Catfolk,
            ..default()
        },
        NpcRole::Guide,
    )
    .costumed(NpcCostume {
        species,
        ..default()
    })
}

#[test]
fn each_uncovered_head_has_four_distinct_styles() {
    for species in Species::ALL.into_iter().skip(1) {
        let mut avatar = actor(species);
        avatar.costume.head = baylee_world_protocol::Headdress::Bare;
        let mut cuts = Vec::new();
        for style in 0..4 {
            avatar.appearance.style = style;
            let mut p = Palette::new(avatar.appearance);
            palette(&mut p, avatar);
            let skull = head(&p, avatar).0.mesh();
            let Some(Float32x3(positions)) = skull.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("{species:?} missing head");
            };
            assert!(!cuts.contains(positions), "{species:?}, style {style}");
            cuts.push(positions.clone());
        }
    }
}

#[test]
fn anatomy_has_normalized_surfaces_and_fits_below_its_label() {
    let mut shapes = Vec::new();
    for species in Species::ALL.into_iter().skip(1) {
        let avatar = actor(species);
        assert_eq!(avatar.appearance.people, People::Human);
        let pose = Pose::sample(avatar, &ActorMotion::default(), 0., true);
        let mut p = Palette::new(avatar.appearance);
        palette(&mut p, avatar);
        let (skull, eyes) = head(&p, avatar);
        let mut parts = vec![(Joint::Head, skull), (Joint::Eyes, eyes)];
        append(&mut parts, &p, avatar);
        let mut indices = 0;
        for (joint, part) in parts {
            let mesh = part.mesh();
            let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("{species:?} missing positions");
            };
            let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!("{species:?} missing normals");
            };
            assert!(!points.is_empty() && normals.len() == points.len());
            if matches!(joint, Joint::Head) {
                assert!(
                    !shapes.contains(points),
                    "{species:?} duplicates another skull"
                );
                shapes.push(points.clone());
            }
            indices += mesh.indices().unwrap().len();
            let pivot = pose.at(joint);
            for (&position, &normal) in points.iter().zip(normals) {
                let at = pivot.transform_point(Vec3::from(position));
                assert!(
                    at.is_finite() && at.x.abs() < 1.38 && at.z.abs() < 1.,
                    "{species:?} at {at}"
                );
                assert!(
                    (0.0..avatar.label_height()).contains(&at.y),
                    "{species:?} at {at}"
                );
                assert!(
                    Vec3::from(normal).is_normalized(),
                    "{species:?} at {position:?} has {normal:?}"
                );
            }
        }
        assert!(
            indices < 110_000,
            "{species:?} has {indices} indices in anatomy alone"
        );
    }
}

#[test]
fn short_and_long_limbs_stay_connected_at_a_run() {
    for species in Species::ALL.into_iter().skip(1) {
        let mut avatar = actor(species);
        for physique in [1, 2] {
            avatar.appearance.physique = physique;
            for step in 0..24_u8 {
                let phase = f32::from(step) * std::f32::consts::TAU / 24.;
                let pose = Pose::sample(avatar, &ActorMotion { speed: 5., phase }, 2., false);
                for side in 0..2 {
                    for (start, end, length) in [
                        (Joint::Thigh(side), Joint::Shin(side), 0.366),
                        (Joint::Shin(side), Joint::Shoe(side), 0.366),
                        (Joint::Sleeve(side), Joint::Wrist(side), 0.246),
                    ] {
                        let point = pose.at(start).transform_point(Vec3::NEG_Y * length);
                        let gap = point.distance(pose.at(end).translation);
                        assert!(gap < 0.004, "{species:?}, build {physique} gap of {gap} m");
                    }
                }
            }
        }
    }
}

#[test]
fn wing_hands_articulate_relative_to_arms_and_settle_in_reduced_motion() {
    for species in [
        Species::Angel,
        Species::Demon,
        Species::Raven,
        Species::Owl,
        Species::Hawk,
        Species::Drake,
    ] {
        let avatar = actor(species);
        let mut parts = Vec::new();
        append(&mut parts, &Palette::new(avatar.appearance), avatar);
        assert_eq!(
            parts
                .iter()
                .filter(|(joint, _)| matches!(joint, Joint::Wing(_)))
                .count(),
            4
        );
        let gait = ActorMotion {
            speed: 4.7,
            phase: 2.41,
        };
        let rest = Pose::sample(avatar, &ActorMotion::default(), 0., true);
        let frozen = Pose::sample(avatar, &gait, 3.19, true);
        let moving = Pose::sample(avatar, &gait, 3.19, false);
        for index in 0..2 {
            let hand = Joint::Wing(index + 2);
            let arm = Joint::Wing(index);
            assert_eq!(rest.at(arm), frozen.at(arm));
            assert_eq!(rest.at(hand), frozen.at(hand));
            let relative = |pose: &Pose| pose.at(arm).rotation.inverse() * pose.at(hand).rotation;
            assert!(
                relative(&rest).angle_between(relative(&moving)) > 0.01,
                "{species:?}"
            );
        }
    }
}
