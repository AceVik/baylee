use std::f32::consts::TAU;

use baylee_world_protocol::People;
use bevy::mesh::VertexAttributeValues::Float32x3;

use super::*;

#[test]
fn every_cut_has_indexed_finite_geometry_within_the_editor_frame() {
    let pose = Pose::sample(&ActorMotion::default(), 0., true);
    for people in [People::Human, People::Catfolk] {
        for style in 0..4 {
            for role in [
                None,
                Some(NpcRole::Warden),
                Some(NpcRole::Merchant),
                Some(NpcRole::Villager),
                Some(NpcRole::Guide),
                Some(NpcRole::Enemy),
            ] {
                let mut look = Avatar::player(Appearance {
                    people,
                    style,
                    ..default()
                })
                .equipped(&[Item::Band, Item::Charm, Item::Boots]);
                look.role = role;
                let mut highest = 0_f32;
                let mut lowest = 1_f32;
                let mut triangles = 0;
                for (joint, surface) in look.parts() {
                    let mesh = surface.mesh();
                    let indices = mesh.indices().unwrap();
                    triangles += indices.len() / 3;
                    let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                        panic!("missing joint positions");
                    };
                    assert!(indices.iter().all(|i| i < vertices.len()));
                    for point in vertices {
                        let p = pose.at(joint).transform_point(Vec3::from(*point));
                        assert!(p.is_finite() && p.x.abs() < 0.64 && p.z.abs() < 0.85, "{p}");
                        highest = highest.max(p.y);
                        lowest = lowest.min(p.y);
                    }
                    let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                        panic!("missing joint normals");
                    };
                    assert_eq!(normals.len(), vertices.len());
                    for (&n, &pos) in normals.iter().zip(vertices) {
                        assert!(Vec3::from(n).is_normalized(), "vertex {pos:?} has {n:?}");
                    }
                }
                assert!(
                    triangles < 24000,
                    "{triangles} triangles in {role:?} {people:?}"
                );
                assert!(
                    lowest.abs() < 0.001 && (1.76..2.1).contains(&highest),
                    "{lowest}..{highest}"
                );
            }
        }
    }
}

#[test]
fn gait_keeps_ankles_and_knees_connected_and_boot_soles_above_ground() {
    for tick in 0_u16..=120 {
        for speed in [0., 1., 3., 6.] {
            let frame = ActorMotion {
                speed,
                phase: f32::from(tick) * TAU / 120.,
            };
            let pose = Pose::sample(&frame, 1.3, false);
            for i in 0..2 {
                let foot = pose.at(Joint::Shoe(i));
                let calf = pose.at(Joint::Shin(i));
                let thigh = pose.at(Joint::Thigh(i));
                for (from, to) in [(thigh, calf), (calf, foot)] {
                    let error = from
                        .transform_point(Vec3::NEG_Y * 0.366)
                        .distance(to.translation);
                    assert!(
                        error < 0.004,
                        "gait phase {} disjoint by {error} m",
                        frame.phase
                    );
                }
                for z in [-0.1, 0.22] {
                    assert!(foot.transform_point(vec3(0., -0.1, z)).y > -0.001);
                }
            }
        }
    }
}

#[test]
fn reduced_motion_holds_the_same_rest_pose_at_any_phase() {
    let walking = ActorMotion {
        speed: 5.1,
        phase: 1.5,
    };
    let still = Pose::sample(&ActorMotion::default(), 0., true);
    let reduced = Pose::sample(&walking, 3.51, true);
    let animated = Pose::sample(&walking, 3.51, false);
    let look = Avatar::player(Appearance {
        people: People::Catfolk,
        ..default()
    });
    for (joint, _) in look.parts() {
        assert_eq!(still.at(joint), reduced.at(joint));
    }
    assert!(animated.at(Joint::Eyes).scale.y < 0.1);
    assert_ne!(animated.at(Joint::Tail), still.at(Joint::Tail));
    assert_ne!(animated.at(Joint::Shoe(0)), still.at(Joint::Shoe(0)));
}

#[test]
fn appearance_controls_and_equipment_change_the_rendered_model() {
    let model = |appearance: Appearance, equipment: &[Item]| {
        let mut points = Vec::new();
        let mut paint = Vec::new();
        for (_, surface) in Avatar::player(appearance).equipped(equipment).parts() {
            let mesh = surface.mesh();
            points.extend_from_slice(
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .get_bytes(),
            );
            paint.extend_from_slice(mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().get_bytes());
        }
        (points, paint)
    };
    let base = Appearance::default();
    let initial = model(base, &[]);
    for swatch in 1..6 {
        for appearance in [
            Appearance {
                hair: swatch,
                ..base
            },
            Appearance {
                eyes: swatch,
                ..base
            },
            Appearance {
                cloak: swatch,
                ..base
            },
            Appearance {
                skin: swatch,
                ..base
            },
        ] {
            let (geometry, color) = model(appearance, &[]);
            assert!(
                geometry == initial.0 && color != initial.1,
                "{appearance:?}"
            );
        }
    }
    for style in 1..4 {
        assert!(model(Appearance { style, ..base }, &[]).0 != initial.0);
    }
    for extra in [Item::Boots, Item::Charm, Item::Band] {
        assert!(model(base, &[extra]).0 != initial.0);
    }
}

#[test]
fn editor_replaces_only_the_rig_and_releases_an_unworn_look() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<MotionSettings>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(AvatarPlugin);
    let look = Avatar::player(Appearance::default());
    let a = app.world_mut().spawn((look, ActorMotion::default())).id();
    let b = app.world_mut().spawn((look, ActorMotion::default())).id();
    let name = app.world_mut().spawn(ChildOf(a)).id();
    app.update();
    let outfit = |actor| Arc::downgrade(&app.world().get::<Rig>(actor).unwrap().costume);
    let old = outfit(a);
    assert!(old.ptr_eq(&outfit(b)));
    app.world_mut()
        .entity_mut(a)
        .insert(Avatar::player(Appearance {
            people: People::Catfolk,
            ..default()
        }));
    app.update();
    assert_eq!(app.world().get::<Children>(a).unwrap().len(), 17);
    assert!(app.world().entities().contains(name));
    app.world_mut().despawn(b);
    app.update();
    assert!(old.upgrade().is_none());
}
