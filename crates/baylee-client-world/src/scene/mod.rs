//! The garden city, glade and vault share locally rendered landmarks.
//! Positions are metres. Positive z points south, the river runs
//! east–west and north is the far side of the player's screen.

pub(super) mod arena;
mod armillary;
mod city;
pub(crate) mod drops;
mod dungeon;
pub(super) mod fire;
mod garden;
mod geometry;
pub(super) mod highlands;
mod homeland;
mod kit;
pub(super) mod lod;
mod magic;
mod market;
mod outskirts;
mod reveal;
mod shore;
mod terrain;
mod town;
pub(super) mod trails;
pub(super) mod wilds;
mod wood;
pub use terrain::map_roads;

use baylee_world_protocol::Zone;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
pub(super) use garden::GardenPlugin;
use geometry::{Patch, Scatter, radial};
pub(super) use homeland::frame_portrait;
use terrain::Surface;
pub(super) use terrain::{TerrainAssets, TerrainPlugin};

use super::{MotionSettings, View};

const IVORY: u32 = 0xff_e6_bf;
const TEAL: u32 = 0x1e_67_6e;
const INK: u32 = 0x19_3b_4a;
const GOLD: u32 = 0xe9_ad_52;
const BRONZE: u32 = 0x76_50_34;

const MODELS: [&[u8]; 7] = [
    include_bytes!("../../../baylee-client/assets/world/models/fountain.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/lamp.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/house.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/tavern.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/ruin.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/clock.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/townhouse.bin"),
];

#[derive(Clone, Copy)]
pub(crate) enum Landmark {
    Fountain,
    Lamp,
    House,
    Tavern,
    Ruin,
    Clock,
    Townhouse,
}

#[derive(Component)]
pub(super) struct Cover {
    radius: f32,
    height: f32,
    transparent: bool,
}

impl Cover {
    fn crossed(
        &self,
        wall: Option<&dungeon::Wall>,
        delta: Vec2,
        horizontal: Vec2,
        rise: f32,
    ) -> bool {
        // Clear the original sight line immediately. Require another 12 cm
        // of clearance before restoring a canopy, wall and its fixtures so
        // short position corrections cannot flash the opaque mesh back on.
        let margin = if self.transparent { 0.12 } else { 0.0 };
        if let Some(wall) = wall {
            return wall.crossed(delta, horizontal, rise, self.height, margin);
        }
        let ahead = delta.dot(horizontal);
        let radius = self.radius + margin;
        ahead > -margin
            && delta.perp_dot(horizontal).abs() < radius + 0.32
            && (ahead - radius).max(0.0) * rise < self.height
    }
}

#[derive(Component)]
pub(super) struct Drift {
    speed: f32,
    swing: Vec3,
    spin: f32,
    origin: Vec3,
}

/// Material and mesh handles drop when the last prop using them is removed.
struct Painter<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    parent: Entity,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
    inlay: Option<Handle<StandardMaterial>>,
    fire: Option<fire::Kit>,
    matte: Handle<StandardMaterial>,
    models: [Option<Handle<Mesh>>; MODELS.len()],
}

impl<'a, 'w, 's> Painter<'a, 'w, 's> {
    fn new(
        commands: &'a mut Commands<'w, 's>,
        parent: Entity,
        meshes: &'a mut Assets<Mesh>,
        materials: &'a mut Assets<StandardMaterial>,
    ) -> Self {
        let matte = materials.add(matte());
        Self {
            commands,
            parent,
            meshes,
            materials,
            inlay: None,
            fire: None,
            matte,
            models: default(),
        }
    }

    fn prop(
        &mut self,
        mesh: Handle<Mesh>,
        mat: Handle<StandardMaterial>,
        pose: Transform,
    ) -> Entity {
        self.commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                pose,
                ChildOf(self.parent),
                Pickable::IGNORE,
            ))
            .id()
    }

    fn detail(&mut self, patch: Patch, p: Vec3) -> Entity {
        let mesh = self.meshes.add(patch.mesh());
        self.prop(mesh, self.matte.clone(), Transform::from_translation(p))
    }

    /// Wear the stone's grain through every enamel and brass border.
    fn inlay(&mut self, patch: Patch, at: Vec3) {
        let mesh = self.meshes.add(patch.paved(at));
        let mat = self.inlay.as_ref().unwrap_or(&self.matte).clone();
        let id = self.prop(mesh, mat, Transform::from_translation(at));
        self.commands.entity(id).insert(NotShadowCaster);
    }

    /// The small population of sight-line blockers gets independently
    /// fadeable materials. All other scenery shares a single opaque material.
    fn building(
        &mut self,
        mesh: Handle<Mesh>,
        pose: Transform,
        radius: f32,
        height: f32,
    ) -> Entity {
        let mat = self.materials.add(matte());
        let id = self.prop(mesh, mat, pose);
        self.commands.entity(id).insert(Cover {
            radius,
            height,
            transparent: false,
        });
        id
    }

    fn landmark(&mut self, landmark: Landmark, at: Vec3, yaw: f32) {
        let index = landmark as usize;
        let slot = &mut self.models[index];
        if slot.is_none() {
            let Some(art) = Patch::from_blender(MODELS[index]) else {
                error!("Adventure model {index} has an invalid triangle list.");
                return;
            };
            *slot = Some(self.meshes.add(art.mesh()));
        }
        let Some(mesh) = slot.clone() else { return };
        let pose = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
        match landmark {
            Landmark::Lamp => {
                self.prop(mesh, self.matte.clone(), pose);
                crate::camera::lantern(self.commands, self.parent, at + Vec3::Y * 1.93);
            }
            Landmark::Fountain => {
                self.building(mesh, pose, 1.15, 2.45);
            }
            Landmark::Ruin => {
                self.building(mesh, pose, 0.79, 4.0);
            }
            Landmark::Clock | Landmark::House | Landmark::Tavern | Landmark::Townhouse => {
                let height = if matches!(landmark, Landmark::Clock) {
                    8.5
                } else {
                    6.25
                };
                self.building(mesh, pose, 3.8, height);
                if at.x.abs() < 12.0 && at.z > -22.0 {
                    crate::camera::window_glow(self.commands, self.parent, pose, landmark);
                }
            }
        }
    }

    fn threshold(&mut self, at: Vec3) {
        let scale = 0.48;
        let mut inlay = Patch::default();
        for (r, outer, hue) in [
            (1.57, 1.64, GOLD),
            (1.64, 1.85, TEAL),
            (1.85, 1.88, IVORY),
            (2.81, 2.88, TEAL),
            (2.88, 2.91, GOLD),
        ] {
            inlay.band(Vec3::ZERO, r * scale, outer * scale, 84, hue);
        }
        for i in 0..28 {
            let dir = radial(i, 28) * scale;
            let w = Vec3::Y.cross(dir) * 0.08;
            let mid = dir * 2.18;
            let tip = dir * if i % 7 == 0 { 2.76 } else { 2.47 };
            inlay.tri(mid - w, dir * 1.89, mid + w, TEAL);
            inlay.tri(mid + w, tip, mid - w, GOLD);
            inlay.band(dir * 1.744 + Vec3::Y * 0.003, 0.0, 0.053, 4, IVORY);
        }
        self.inlay(inlay, at + Vec3::Y * 0.016);
    }
}

fn matte() -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: 0.88,
        reflectance: 0.23,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Contact darkening under shoes matters most when the avatar stands in an
/// already shadowed alley. Only the centre is dark. The rim is transparent.
pub(super) fn footprint(hero: bool) -> Mesh {
    let mut stamp = Patch::default();
    let centre = [0.009, 0.008, 0.026, 0.58];
    let edge = [0.009, 0.008, 0.026, 0.0];
    for i in 0..24 {
        stamp.tri_coloured(
            Vec3::ZERO,
            radial(i, 24) * 0.46,
            radial((i + 1) % 24, 24) * 0.46,
            [centre, edge, edge],
        );
    }
    if hero {
        for (r, outer, paint) in [
            (0.473, 0.49, INK),
            (0.49, 0.528, 0xff_fc_db),
            (0.528, 0.545, TEAL),
        ] {
            stamp.band(Vec3::ZERO, r, outer, 60, paint);
        }
    }
    stamp.mesh()
}

pub(super) fn paint(
    view: View,
    snapshot: Option<&baylee_world_protocol::Snapshot>,
    parent: Entity,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    terrain: &mut TerrainAssets,
) {
    let mut draw = Painter::new(commands, parent, meshes, materials);
    match view {
        View::Explore(zone, _) => {
            let Some(snapshot) = snapshot else { return };
            terrain::paint(&mut draw, zone, snapshot, terrain);
            magic::weather(&mut draw, zone, snapshot.routes.radius(zone));
            match zone {
                Zone::Town => town::paint(&mut draw),
                Zone::Forest => wood::paint(&mut draw, snapshot),
                Zone::Dungeon => dungeon::paint(&mut draw, &snapshot.obstacles),
                Zone::Meadow | Zone::Fen | Zone::Ridge | Zone::Frost | Zone::Gorge => {
                    wilds::paint(
                        &mut draw,
                        zone,
                        &snapshot.obstacles,
                        snapshot.routes.radius(zone),
                        &snapshot.scenery,
                    );
                }
                Zone::Bloom | Zone::Summit => {
                    highlands::paint(&mut draw, zone, &snapshot.obstacles);
                }
                Zone::Capital | Zone::Harbor => {
                    city::paint(&mut draw, zone, &snapshot.obstacles);
                    if zone == Zone::Capital {
                        armillary::paint(&mut draw);
                    }
                }
            }
            kit::paint(&mut draw, &snapshot.scenery);
            draw.threshold(crate::ground(snapshot.waypoint()));
            trails::paint(&mut draw, &snapshot.exits, snapshot.waypoint());
        }
        View::Create => {
            garden::portrait(&mut draw);
            homeland::mount(&mut draw, &mut terrain.images);
        }
        View::Away => {}
    }
}

pub(super) fn animate(
    settings: Res<MotionSettings>,
    time: Res<Time>,
    mut motes: Query<(&Drift, &mut Transform)>,
    current: Query<Ref<MeshMaterial3d<Surface>>>,
    mut surfaces: ResMut<Assets<Surface>>,
) {
    for material in &current {
        if settings.is_changed() || material.is_changed() {
            terrain::flow(&mut surfaces, &material.0, settings.reduced);
        }
    }
    for (spec, mut pose) in &mut motes {
        if settings.reduced {
            pose.set_if_neq(Transform::from_translation(spec.origin));
            continue;
        }
        let t = time.elapsed_secs_wrapped() * spec.speed;
        pose.translation = spec.origin + spec.swing * t.sin();
        pose.rotation = Quat::from_rotation_y(t * spec.spin);
    }
}

/// Clear the line of sight to the player immediately. Masonry comes back
/// softly as the hero emerges from behind it.
pub(super) fn occlusion(
    camera: Query<Ref<Transform>, With<super::WorldCamera>>,
    player: Query<Ref<Transform>, With<super::actors::Hero>>,
    mut houses: Query<(Entity, &Transform, &mut Cover, Option<&dungeon::Wall>)>,
    moved_cover: Query<(), (With<Cover>, Changed<Transform>)>,
    mut fittings: Query<(&fire::Mount, &mut Visibility)>,
    mut masonry: reveal::Masonry,
) {
    masonry.advance();
    let (Ok(camera), Ok(hero)) = (camera.single(), player.single()) else {
        return;
    };
    // The region's blockers are static. A return portal can still appear
    // while stationary, and must be checked on the frame it is mounted.
    if !hero.is_changed() && !camera.is_changed() && moved_cover.is_empty() {
        return;
    }
    let direction = camera.back().as_vec3();
    let horizontal = direction.xz().normalize_or_zero();
    let rise = direction.y / direction.xz().length().max(0.01);
    for (entity, pose, mut cover, wall) in &mut houses {
        let delta = pose.translation.xz() - hero.translation.xz();
        let crossed = cover.crossed(wall, delta, horizontal, rise);
        if crossed == cover.transparent {
            continue;
        }
        // The garden shares one masked and one translucent material. Its
        // plugin picks the matching handle after this visibility pass.
        cover.transparent = crossed;
        masonry.crossed(entity, crossed);
    }
    // Hide the fixture with its support. Keep the warm pool of light
    // continuous as the character walks through the opening.
    for (mount, mut visibility) in &mut fittings {
        if let Ok((_, _, cover, _)) = houses.get(mount.0) {
            visibility.set_if_neq(if cover.transparent {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_forest_waypoint_lights_the_region_and_retires_with_its_signposts() {
        let mut app = App::new();
        let parent = app.world_mut().spawn_empty().id();
        let forest = crate::tests::snapshot(Zone::Forest);
        let at = forest.waypoint();
        let posts = forest
            .exits
            .iter()
            .flat_map(|gate| trails::posts(gate, at))
            .count();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        {
            let mut commands = app.world_mut().commands();
            let mut draw = Painter::new(&mut commands, parent, &mut meshes, &mut materials);
            draw.threshold(crate::ground(at));
            trails::paint(&mut draw, &forest.exits, at);
        }
        app.world_mut().flush();
        app.insert_resource(meshes)
            .init_resource::<Time>()
            .init_resource::<MotionSettings>()
            .insert_resource(crate::Stage {
                root: Some(parent),
                view: View::Explore(Zone::Forest, forest.exit),
                ..default()
            })
            .insert_resource(baylee_world_client_core::WorldClient {
                view: Some(Box::new(forest)),
                ..default()
            });
        magic::install(&mut app);
        app.update();
        let world = app.world_mut();
        let mut lights = world.query::<(&PointLight, &ChildOf)>();
        let (light, owner) = lights.single(world).unwrap();
        let color = light.color.to_linear();
        assert!(color.blue > color.red);
        assert_eq!(
            world.get::<Transform>(owner.parent()).unwrap().translation,
            crate::ground(at)
        );
        assert_eq!(world.query::<&Cover>().iter(world).count(), posts + 1);
        world.despawn(parent);
        assert!(lights.iter(world).next().is_none());
        assert!(world.query::<&Cover>().iter(world).next().is_none());
    }

    #[test]
    fn shipped_sculptures_are_complete_triangle_lists() {
        for bytes in MODELS {
            let model =
                Patch::from_blender(bytes).expect("A packaged landmark is missing geometry");
            assert!(model.mesh().count_vertices() >= 3);
            assert!(Patch::from_blender(&bytes[1..]).is_none());
        }
    }
}
