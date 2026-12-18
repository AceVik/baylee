mod finishes;
mod framing;
mod gestures;
mod proportions;
mod stride;

use std::f32::consts::TAU;

use baylee_world_protocol::{Gender, People};
use bevy::mesh::VertexAttributeValues::Float32x3;

use super::*;

#[test]
fn hair_fibres_stay_off_the_face_including_at_the_lock_tips() {
    let paint = Palette::new(default());
    let mut head = Sculpt::default();
    head.bead(paint.skin, Vec3::ZERO, Vec3::ONE);
    let mut skin = Sculpt::default();
    skin.bead(paint.skin, Vec3::ZERO, Vec3::ONE);
    let start = skin.mesh().count_vertices();
    head.lock(
        paint.hair,
        1.,
        &[(Vec3::ZERO, 1.), (Vec3::Y, 1.), (Vec3::Y * 2., 0.1)],
    );
    let mesh = head.portrait_mesh();
    let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
        mesh.attribute(Mesh::ATTRIBUTE_UV_0)
    else {
        panic!()
    };
    assert!(start > 0 && uv.len() > start);
    assert!(uv[..start].iter().all(|p| p[1].abs() < f32::EPSILON));
    assert!(
        uv[start..]
            .iter()
            .all(|p| (0.2..=1.).contains(&p[1]) && (0.0..=1.).contains(&p[0]))
    );
}

#[test]
fn short_fur_is_confined_to_the_catfolk_skull() {
    for people in [People::Human, People::Catfolk] {
        let palette = Palette::new(Appearance {
            people,
            ..default()
        });
        let mesh = face::head(&palette).portrait_mesh();
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!()
        };
        assert!(uv.iter().flatten().all(|v| (0.0..=1.).contains(v)));
        // The first row belongs to the skull. Accessories sample the
        // unpainted band even when the underlying skin carries a coat.
        assert_eq!(uv[0][0] > 0.5, people == People::Catfolk);
        assert!(uv[0][1] > 0.19);
        assert!(uv.iter().any(|v| v[1].abs() < f32::EPSILON));
    }
}

#[test]
fn narrow_trim_reflects_radially_without_pull_from_the_end_caps() {
    let mut cuff = Sculpt::default();
    cuff.profile(
        Palette::new(default()).gold,
        &[
            [0., 11., 11., 0.],
            [0.07, 11., 11., 0.],
            [1.32, 11., 11., 0.],
        ],
    );
    let mesh = cuff.mesh();
    let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!()
    };
    let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
        panic!()
    };
    for (&point, &normal) in points.iter().zip(normals) {
        let outward = Vec3::from(point).with_y(0.);
        if outward.length_squared() > 0. {
            assert!(outward.normalize().dot(Vec3::from(normal)) > 0.999);
        }
    }
}

#[test]
fn every_cut_has_indexed_finite_geometry_within_the_editor_frame() {
    for people in People::ALL {
        for style in 0..Appearance::STYLES {
            for gender in [Gender::Masculine, Gender::Feminine] {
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
                        gender,
                        ..default()
                    })
                    .equipped(&[Item::Band, Item::Charm, Item::Boots]);
                    look.role = role;
                    let pose = Pose::sample(look, &ActorMotion::default(), 0., true);
                    let mut highest = 0_f32;
                    let mut lowest = 1_f32;
                    let mut triangles = 0;
                    for (joint, surface) in look.parts() {
                        let mesh = surface.mesh();
                        let indices = mesh.indices().unwrap();
                        triangles += indices.len() / 3;
                        let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                        else {
                            panic!("missing joint positions");
                        };
                        assert!(indices.iter().all(|i| i < vertices.len()));
                        for point in vertices {
                            let p = pose.at(joint).transform_point(Vec3::from(*point));
                            assert!(p.is_finite() && p.x.abs() < 0.64 && p.z.abs() < 0.85, "{p}");
                            highest = highest.max(p.y);
                            lowest = lowest.min(p.y);
                        }
                        let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                        else {
                            panic!("missing joint normals");
                        };
                        assert_eq!(normals.len(), vertices.len());
                        for (&n, &pos) in normals.iter().zip(vertices) {
                            assert!(Vec3::from(n).is_normalized(), "vertex {pos:?} has {n:?}");
                        }
                    }
                    assert!(
                        triangles < 24000,
                        "{triangles} triangles in {role:?} {people:?} {gender:?} style {style}"
                    );
                    let height = match people {
                        People::Dwarf => 1.35..1.59,
                        People::Human
                        | People::Elf
                        | People::Catfolk
                        | People::Foxfolk
                        | People::Riverfolk
                        | People::Stoneborn
                        | People::Vampire => 1.63..1.96,
                    };
                    assert!(
                        lowest.abs() < 0.001 && height.contains(&highest),
                        "{lowest}..{highest} {people:?} {gender:?} style {style}"
                    );
                }
            }
        }
    }
}

#[test]
fn gait_keeps_ankles_and_knees_connected_and_boot_soles_above_ground() {
    for people in People::ALL {
        for gender in [Gender::Masculine, Gender::Feminine] {
            for physique in 0..3 {
                check_stride(Avatar::player(Appearance {
                    people,
                    gender,
                    physique,
                    ..default()
                }));
            }
        }
    }
}

fn check_stride(look: Avatar) {
    for tick in 0_u16..=120 {
        for speed in [0., 1., 3., 6.] {
            let frame = ActorMotion {
                speed,
                phase: f32::from(tick) * TAU / 120.,
            };
            let pose = Pose::sample(look, &frame, 1.3, false);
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
fn each_planted_boot_holds_its_world_position_in_walk_and_run() {
    for people in People::ALL {
        let look = Avatar::player(Appearance {
            people,
            ..default()
        });
        for speed in [0.55, 1.4, 3.2, 5.] {
            let cycle = cycle_metres(speed) * look.stature();
            let stance = gait::Gait::support_fraction(motion::Build::for_avatar(look), speed);
            for (foot, offset) in [(0, 0.5), (1, 0.)] {
                let contact = |progress, z| {
                    let time = stance * progress;
                    let frame = ActorMotion {
                        speed,
                        phase: (time + offset) * TAU,
                    };
                    let pose = Pose::sample(look, &frame, time, false);
                    pose.at(Joint::Shoe(foot))
                        .transform_point(vec3(0., -0.10, z))
                        + Vec3::Z * cycle * time
                };
                for t in [0., 0.05, 0.2, 0.35, 0.63, 0.77, 0.91, 1.] {
                    let z = if t < 0.5 { -0.10 } else { 0.22 };
                    let at = contact(t, z);
                    assert!(
                        at.y.abs() < 0.0001 && at.distance(contact(0.5, z)) < 0.0001,
                        "{people:?} at {speed} m/s, stance {t}, contact {at}"
                    );
                }
            }
        }
    }
}

#[test]
fn professions_have_distinct_gestures_that_fade_into_the_same_stride() {
    let mut poses = Vec::new();
    let moving = ActorMotion {
        speed: 4.,
        phase: 2.1,
    };
    let walking = Pose::sample(Avatar::player(default()), &moving, 3.4, false);
    for role in [
        NpcRole::Guide,
        NpcRole::Warden,
        NpcRole::Villager,
        NpcRole::Merchant,
        NpcRole::Enemy,
    ] {
        let look = Avatar::npc(default(), role);
        let cue = Pose::sample(look, &ActorMotion::default(), 3.4, false);
        let gesture = [cue.at(Joint::Wrist(0)), cue.at(Joint::Wrist(1))];
        assert!(!poses.contains(&gesture), "{role:?}");
        poses.push(gesture);
        let patrol = Pose::sample(look, &moving, 3.4, false);
        let reduced = Pose::sample(look, &moving, 3.4, true);
        let rest = Pose::sample(look, &ActorMotion::default(), 0., true);
        for joint in [Joint::Wrist(0), Joint::Wrist(1), Joint::Head, Joint::Body] {
            assert_eq!(patrol.at(joint), walking.at(joint));
            assert_eq!(reduced.at(joint), rest.at(joint));
        }
    }
}

#[test]
fn reduced_motion_holds_the_same_rest_pose_at_any_phase() {
    let walking = ActorMotion {
        speed: 5.1,
        phase: 1.5,
    };
    let look = Avatar::player(Appearance {
        people: People::Catfolk,
        ..default()
    });
    let still = Pose::sample(look, &ActorMotion::default(), 0., true);
    let reduced = Pose::sample(look, &walking, 3.51, true);
    let animated = Pose::sample(look, &walking, 3.51, false);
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
    let feminine = Appearance {
        gender: Gender::Feminine,
        ..base
    };
    let legacy = Appearance {
        gender: Gender::Legacy,
        ..base
    };
    assert!(model(feminine, &[]).0 != initial.0);
    assert_eq!(model(legacy, &[]), initial);
    for face in 1..4 {
        assert!(model(Appearance { face, ..base }, &[]).0 != initial.0);
    }
    for extra in Item::ALL {
        assert_eq!(
            model(base, &[extra]).0 != initial.0,
            extra.equippable(),
            "{extra:?}"
        );
    }
}

#[test]
fn each_build_has_distinct_shoulders_and_fits_the_portrait_wearing_a_full_set() {
    for people in People::ALL {
        for gender in [Gender::Masculine, Gender::Feminine] {
            let shoulder = |physique| {
                let look = Avatar::player(Appearance {
                    people,
                    gender,
                    physique,
                    ..default()
                });
                Pose::sample(look, &ActorMotion::default(), 0., true)
                    .at(Joint::Sleeve(1))
                    .translation
                    .x
            };
            assert!(shoulder(1) < shoulder(0) && shoulder(0) < shoulder(2));
            for (head, shoulders) in [
                (Item::Crown, Item::Mantle),
                (Item::Hood, Item::Pauldrons),
                (Item::Crown, Item::Pauldrons),
                (Item::Hood, Item::Mantle),
            ] {
                let avatar = Avatar::player(Appearance {
                    gender,
                    people,
                    physique: 2,
                    face: 3,
                    style: 3,
                    ..default()
                })
                .equipped(&[
                    head,
                    shoulders,
                    Item::Band,
                    Item::Charm,
                    Item::Boots,
                ]);
                check_costume(avatar);
            }
        }
    }
}

fn check_costume(look: Avatar) {
    let pose = Pose::sample(look, &ActorMotion::default(), 0., true);
    let mut triangles = 0;
    for (joint, surface) in look.parts() {
        let mesh = surface.mesh();
        triangles += mesh.indices().unwrap().len() / 3;
        let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!()
        };
        let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
            panic!()
        };
        for (&point, &normal) in vertices.iter().zip(normals) {
            let at = pose.at(joint).transform_point(Vec3::from(point));
            assert!(at.x.abs() < 0.63 && (-0.001..2.055).contains(&at.y), "{at}");
            assert!(Vec3::from(normal).is_normalized(), "{normal:?}");
        }
    }
    assert!(triangles < 28_000, "{triangles} triangles in full costume");
}

#[test]
fn inventory_uses_the_hero_costume_and_releases_the_private_camera_on_close() {
    use baylee_world_client_core::{Phase, WorldClient};
    use baylee_world_protocol::Zone;
    use bevy::camera::visibility::RenderLayers;

    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<MotionSettings>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(AvatarPlugin);
    let mut snapshot = crate::tests::snapshot(Zone::Town);
    snapshot.me.inventory = vec![Item::Hood, Item::BoarCap];
    snapshot.me.equipped = vec![Item::Hood];
    let hero = Avatar::player(snapshot.me.appearance);
    let traveller = app
        .world_mut()
        .spawn((hero.equipped(&[Item::Hood]), ActorMotion::default()))
        .id();
    app.insert_resource(WorldClient {
        phase: Phase::Exploring,
        view: Some(Box::new(snapshot)),
        bag_open: true,
        ..default()
    });
    app.update();
    let world = app.world_mut();
    let doll = world
        .query_filtered::<Entity, With<portrait::Doll>>()
        .single(world)
        .unwrap();
    let camera = world
        .query_filtered::<Entity, With<Camera3d>>()
        .single(world)
        .unwrap();
    let image = world.resource::<CharacterPortrait>().0.clone();
    let costume = world.get::<Rig>(doll).unwrap();
    assert!(Arc::ptr_eq(
        &costume.costume,
        &world.get::<Rig>(traveller).unwrap().costume
    ));
    for &(_, mesh) in &costume.joints {
        assert_eq!(world.get::<RenderLayers>(mesh), Some(&portrait::layer()));
    }
    world
        .resource_mut::<WorldClient>()
        .view
        .as_mut()
        .unwrap()
        .me
        .equipped = vec![Item::BoarCap];
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<CharacterPortrait>().0, image);
    assert!(world.get::<Rig>(doll).unwrap().costume.avatar == hero.equipped(&[Item::BoarCap]));
    assert!(!Arc::ptr_eq(
        &world.get::<Rig>(doll).unwrap().costume,
        &world.get::<Rig>(traveller).unwrap().costume
    ));
    world.resource_mut::<WorldClient>().bag_open = false;
    app.update();
    assert!(!app.world().contains_resource::<CharacterPortrait>());
    assert!(!app.world().entities().contains(doll));
    assert!(!app.world().entities().contains(camera));
    assert!(app.world().entities().contains(traveller));
}

#[test]
fn conversation_shares_the_speakers_costume_and_releases_it_on_a_scene_change() {
    use baylee_world_client_core::{Phase, WorldClient};
    use baylee_world_protocol::{Coat, NpcSpecies, Zone};

    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<MotionSettings>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(AvatarPlugin);
    let mut snapshot = crate::tests::snapshot(Zone::Town);
    let npc = &mut snapshot.npcs[0];
    let id = npc.id;
    npc.costume.species = NpcSpecies::Owl;
    npc.costume.coat = Coat::Astral;
    let speaker = app
        .world_mut()
        .spawn((
            Avatar::resident(npc),
            ActorMotion::default(),
            Person::Inhabitant(id),
        ))
        .id();
    app.insert_resource(WorldClient {
        phase: Phase::Exploring,
        view: Some(Box::new(snapshot)),
        dialogue: Some(id),
        ..default()
    });
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(440));
    app.update();
    let world = app.world_mut();
    let doll = world
        .query_filtered::<Entity, With<portrait::Doll>>()
        .single(world)
        .unwrap();
    assert_eq!(world.resource::<SpeakerPortrait>().id, id);
    assert!(Arc::ptr_eq(
        &world.get::<Rig>(doll).unwrap().costume,
        &world.get::<Rig>(speaker).unwrap().costume
    ));
    let active = world.get::<Rig>(speaker).unwrap();
    let preview = world.get::<Rig>(doll).unwrap();
    assert!(active.attention.engaged > 0.9 && preview.attention.engaged > 0.9);
    for ((_, a), (_, b)) in active.joints.iter().zip(&preview.joints) {
        assert_eq!(world.get::<Transform>(*a), world.get::<Transform>(*b));
    }
    assert!(!world.contains_resource::<CharacterPortrait>());
    {
        let mut client = world.resource_mut::<WorldClient>();
        client.dialogue = None;
        client.bag_open = true;
    }
    app.update();
    assert!(!app.world().contains_resource::<SpeakerPortrait>());
    assert!(!app.world().entities().contains(doll));
    assert!(app.world().contains_resource::<CharacterPortrait>());
    app.world_mut().resource_mut::<WorldClient>().phase = Phase::Duel;
    app.update();
    assert!(!app.world().contains_resource::<CharacterPortrait>());
    let world = app.world_mut();
    assert!(world.query::<&Camera3d>().iter(world).next().is_none());
}

#[test]
fn editor_replaces_only_the_rig_and_releases_an_unworn_look() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<MotionSettings>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(AvatarPlugin);
    let look = Avatar::player(Appearance::default());
    let a = app.world_mut().spawn((look, ActorMotion::default())).id();
    let b = app.world_mut().spawn((look, ActorMotion::default())).id();
    let name = app.world_mut().spawn(ChildOf(a)).id();
    app.update();
    // Both actors share a fabric weave, head albedo and head roughness.
    let shared = app.world().resource::<Assets<Image>>().len();
    assert_eq!(shared, 3);
    let outfit = |actor| Arc::downgrade(&app.world().get::<Rig>(actor).unwrap().costume);
    let old = outfit(a);
    assert!(old.ptr_eq(&outfit(b)));
    let mut tall = look;
    tall.appearance.height = Appearance::MAX_HEIGHT;
    app.world_mut().entity_mut(a).insert(tall);
    app.update();
    let current = app.world().get::<Rig>(a).unwrap();
    assert!(Arc::ptr_eq(&current.costume, &old.upgrade().unwrap()));
    let head = |actor| {
        let rig = app.world().get::<Rig>(actor).unwrap();
        let (_, skull) = rig
            .joints
            .iter()
            .find(|(joint, _)| matches!(joint, Joint::Head))
            .unwrap();
        app.world().get::<Transform>(*skull).unwrap().scale
    };
    assert!(head(a).distance(head(b) * tall.appearance.stature()) < 1e-5);
    app.world_mut()
        .entity_mut(a)
        .insert(Avatar::player(Appearance {
            people: People::Catfolk,
            ..default()
        }));
    app.update();
    let replaced = app.world().get::<Rig>(a).unwrap();
    assert_eq!(app.world().resource::<Assets<Image>>().len(), shared);
    assert_eq!(
        app.world().get::<Children>(a).unwrap().len(),
        replaced.joints.len() + 1
    );
    assert!(app.world().entities().contains(name));
    app.world_mut().despawn(b);
    app.update();
    assert!(old.upgrade().is_none());
}
