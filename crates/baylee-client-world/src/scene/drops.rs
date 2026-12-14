//! Personal rewards exist only while the authoritative character says so.
//! Each has a stationary rarity seal and a floating miniature above it.
use super::{GOLD, IVORY, Patch, radial};
use crate::{MotionSettings, Stage, View, ground};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{GroundDrop, Item, Prize, Slot};
use bevy::{light::NotShadowCaster, prelude::*};

mod models;

#[derive(Component)]
pub(crate) struct Seal(GroundDrop);

#[derive(Component)]
pub(crate) struct Token(f32);

fn swatch(prize: Prize) -> u32 {
    match prize {
        Prize::Card(_) => 0x5c_ff_d6,
        Prize::Gear(item) => {
            let [r, g, b] = item.rarity().rgb();
            u32::from_be_bytes([0, r, g, b])
        }
    }
}

fn seal(color: u32) -> Mesh {
    let mut patch = Patch::default();
    patch.band(Vec3::ZERO, 0.26, 0.41, 48, 0x1e_1a_31);
    patch.band(Vec3::Y * 0.004, 0.32, 0.368, 48, color);
    patch.band(Vec3::Y * 0.005, 0.27, 0.283, 48, GOLD);
    for i in 0..8 {
        let out = radial(i, 8);
        let side = radial(i + 2, 8) * 0.048;
        let center = Vec3::Y * 0.012 + out * 0.389;
        let tip = if i % 2 == 0 { 0.116 } else { 0.063 };
        patch.quad(
            center - out * 0.065,
            center + side,
            center + out * tip,
            center - side,
            color,
        );
    }
    patch.mesh()
}

fn pose(phase: f32, time: f32, reduced: bool) -> Transform {
    let angle = if reduced { 0. } else { time * 2.4 + phase };
    Transform::from_xyz(0., 0.50 + angle.sin() * 0.075, 0.).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        0.38 + angle.sin() * 0.35,
        -0.55,
        -0.1,
    ))
}

fn spawn(
    commands: &mut Commands,
    parent: Entity,
    drop: GroundDrop,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let color = swatch(drop.prize);
    let mat = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let base = commands
        .spawn((
            ChildOf(parent),
            Seal(drop),
            Transform::from_translation(ground(drop.at) + Vec3::Y * 0.041),
            Mesh3d(meshes.add(seal(color))),
            MeshMaterial3d(mat.clone()),
            Pickable::IGNORE,
            NotShadowCaster,
        ))
        .id();
    let phase = f32::from(drop.id.as_bytes()[15]) * 0.03;
    commands.spawn((
        ChildOf(base),
        Token(phase),
        pose(phase, 0., true),
        Mesh3d(meshes.add(models::miniature(drop.prize, color))),
        MeshMaterial3d(mat),
        Pickable::IGNORE,
        NotShadowCaster,
    ));
}

#[allow(clippy::too_many_arguments)] // Host asset stores and hierarchy are borrowed independently.
pub(crate) fn sync(
    mut commands: Commands,
    stage: Res<Stage>,
    client: Option<Res<WorldClient>>,
    time: Res<Time>,
    settings: Res<MotionSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    seals: Query<(Entity, &Seal)>,
    mut tokens: Query<(&Token, &mut Transform)>,
) {
    let Some(parent) = stage.root else { return };
    let Some(view) = client
        .as_ref()
        .and_then(|c| c.view.as_deref())
        .filter(|v| stage.view == View::Explore(v.me.zone, v.exit))
    else {
        return;
    };
    let local = |drop: &GroundDrop| drop.zone == view.me.zone;
    for (entity, seal) in &seals {
        if !local(&seal.0) || !view.me.drops.contains(&seal.0) {
            commands.entity(entity).try_despawn();
        }
    }
    for &drop in &view.me.drops {
        if local(&drop) && !seals.iter().any(|(_, seal)| seal.0 == drop) {
            spawn(&mut commands, parent, drop, &mut meshes, &mut materials);
        }
    }
    for (token, mut transform) in &mut tokens {
        transform.set_if_neq(pose(token.0, time.elapsed_secs(), settings.reduced));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Point, Zone};
    use uuid::Uuid;

    #[test]
    fn each_model_is_a_complete_mesh_and_motion_can_be_disabled() {
        for prize in Item::ALL
            .into_iter()
            .map(Prize::Gear)
            .chain([Prize::Card(1)])
        {
            let mesh = models::miniature(prize, swatch(prize));
            assert!(mesh.count_vertices() >= 48);
            assert!(mesh.count_vertices().is_multiple_of(3));
        }
        assert_eq!(pose(1., 0., true), pose(1., 2., true));
        assert_ne!(pose(1., 0., false), pose(1., 2., false));
    }

    #[test]
    fn draw_only_local_rewards_and_remove_their_children_on_receipt() {
        let mut view = crate::tests::snapshot(Zone::Town);
        for zone in [Zone::Town, Zone::Forest] {
            view.me.drops.push(GroundDrop {
                id: Uuid::now_v7(),
                prize: Prize::Gear(Item::Boots),
                at: Point { x: 0, z: 91 },
                zone,
            });
        }
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();
        app.insert_resource(Stage {
            root: Some(parent),
            view: View::Explore(Zone::Town, view.exit),
            ..default()
        })
        .insert_resource(WorldClient {
            view: Some(Box::new(view)),
            ..default()
        })
        .init_resource::<Time>()
        .init_resource::<MotionSettings>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_systems(Update, sync);
        app.update();
        app.update();
        let mut seals = app.world_mut().query::<&Seal>();
        let mut tokens = app.world_mut().query::<&Token>();
        assert_eq!(seals.single(app.world()).unwrap().0.zone, Zone::Town);
        assert_eq!(tokens.iter(app.world()).count(), 1);
        app.world_mut()
            .resource_mut::<WorldClient>()
            .view
            .as_mut()
            .unwrap()
            .me
            .drops
            .clear();
        app.update();
        assert!(seals.iter(app.world()).next().is_none());
        assert!(tokens.iter(app.world()).next().is_none());
    }
}
