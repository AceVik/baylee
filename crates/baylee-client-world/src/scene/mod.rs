//! The garden city, glade and vault share locally rendered landmarks.
//! Positions are metres. Positive z points south, the river runs
//! east–west and north is the far side of the player's screen.

mod dungeon;
pub(super) mod fire;
mod garden;
mod geometry;
mod kit;
mod market;
mod terrain;
mod town;
mod wood;

use baylee_world_protocol::Zone;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
pub(super) use garden::GardenPlugin;
use geometry::{Patch, Scatter, radial};
use terrain::Surface;
pub(super) use terrain::{TerrainAssets, TerrainPlugin};

use super::{MotionSettings, View};

const IVORY: u32 = 0xff_e6_bf;
const TEAL: u32 = 0x1e_67_6e;
const INK: u32 = 0x19_3b_4a;
const GOLD: u32 = 0xe9_ad_52;
const BRONZE: u32 = 0x76_50_34;

const MODELS: [&[u8]; 8] = [
    include_bytes!("../../../baylee-client/assets/world/models/fountain.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/lamp.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/house.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/tavern.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/portal.bin"),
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
    Portal,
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
            Landmark::Portal => {
                let arch = self.building(mesh, pose, 3.0, 5.2);
                self.threshold(at);
                crate::camera::portal_glow(self.commands, self.parent, at);
                fire::gate(self, arch, at);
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
        let mut inlay = Patch::default();
        for (r, outer, hue) in [
            (1.57, 1.64, GOLD),
            (1.64, 1.85, TEAL),
            (1.85, 1.88, IVORY),
            (2.81, 2.88, TEAL),
            (2.88, 2.91, GOLD),
        ] {
            inlay.band(Vec3::ZERO, r, outer, 84, hue);
        }
        for i in 0..28 {
            let dir = radial(i, 28);
            let w = Vec3::Y.cross(dir) * 0.08;
            let mid = dir * 2.18;
            let tip = dir * if i % 7 == 0 { 2.76 } else { 2.47 };
            inlay.tri(mid - w, dir * 1.89, mid + w, TEAL);
            inlay.tri(mid + w, tip, mid - w, GOLD);
            inlay.band(dir * 1.744 + Vec3::Y * 0.003, 0.0, 0.053, 4, IVORY);
        }
        self.inlay(inlay, at + Vec3::Y * 0.016);
        let mut motes = Patch::default();
        let mut rng = Scatter(0xecef_3576);
        for _ in 0..48 {
            let v = Vec3::new(
                rng.range(-1.78, 1.78),
                rng.range(0.43, 3.8),
                rng.range(-0.38, 0.38),
            );
            let r = rng.range(0.017, 0.042);
            let hue = rng.pick(&[0x90_ff_f5, 0xc3_ff_fb, 0xff_d9_99]);
            motes.quad(
                v - Vec3::Y * r * 2.0,
                v + Vec3::X * r,
                v + Vec3::Y * r * 2.0,
                v - Vec3::X * r,
                hue,
            );
        }
        self.sparkle(
            motes,
            Drift {
                origin: at,
                speed: 0.88,
                swing: Vec3::new(0.04, 0.31, 0.08),
                spin: 0.0,
            },
        );
    }

    fn sparkle(&mut self, patch: Patch, motion: Drift) {
        let mat = self.materials.add(StandardMaterial {
            unlit: true,
            ..matte()
        });
        let mesh = self.meshes.add(patch.mesh());
        let id = self.prop(mesh, mat, Transform::from_translation(motion.origin));
        self.commands.entity(id).insert((NotShadowCaster, motion));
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
        View::Explore(zone, exit) => {
            let Some(snapshot) = snapshot else { return };
            terrain::paint(&mut draw, zone, terrain);
            match zone {
                Zone::Town => town::paint(&mut draw),
                Zone::Forest => wood::paint(&mut draw),
                Zone::Dungeon => dungeon::paint(&mut draw, &snapshot.obstacles),
            }
            kit::paint(&mut draw, &snapshot.scenery);
            draw.landmark(Landmark::Portal, crate::ground(exit), 0.0);
            for passage in snapshot.exits.iter().skip(1) {
                draw.landmark(Landmark::Portal, crate::ground(passage.at), 0.0);
            }
        }
        View::Create => garden::portrait(&mut draw, &mut terrain.images),
        View::Away => {}
    }
}

pub(super) fn animate(
    settings: Res<MotionSettings>,
    time: Res<Time>,
    mut motes: Query<(&Drift, &mut Transform)>,
    current: Query<&MeshMaterial3d<Surface>, With<terrain::River>>,
    surfaces: ResMut<Assets<Surface>>,
) {
    if let Ok(material) = current.single() {
        terrain::flow(surfaces, &material.0, settings.reduced);
    }
    if settings.reduced {
        return;
    }
    for (spec, mut pose) in &mut motes {
        let t = time.elapsed_secs() * spec.speed;
        pose.translation = spec.origin + spec.swing * t.sin();
        pose.rotation = Quat::from_rotation_y(t * spec.spin);
    }
}

/// Fade geometry crossed by the line of sight to the player. Behind the
/// player the occluder can immediately recover, even in narrow alleys.
pub(super) fn occlusion(
    camera: Query<&Transform, With<super::WorldCamera>>,
    player: Query<&Transform, With<super::actors::Hero>>,
    mut houses: Query<(Entity, &Transform, &mut Cover, Option<&dungeon::Wall>)>,
    finishes: Query<&MeshMaterial3d<StandardMaterial>>,
    mut fittings: Query<(&fire::Mount, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Ok(camera), Ok(hero)) = (camera.single(), player.single()) else {
        return;
    };
    let direction = camera.back().as_vec3();
    let horizontal = direction.xz().normalize_or_zero();
    let rise = direction.y / direction.xz().length().max(0.01);
    for (entity, pose, mut cover, wall) in &mut houses {
        let delta = pose.translation.xz() - hero.translation.xz();
        let crossed = if let Some(wall) = wall {
            wall.crossed(delta, horizontal, rise, cover.height)
        } else {
            let ahead = delta.dot(horizontal);
            ahead > 0.0
                && delta.perp_dot(horizontal).abs() < cover.radius + 0.32
                && (ahead - cover.radius).max(0.0) * rise < cover.height
        };
        if crossed == cover.transparent {
            continue;
        }
        // The garden shares one masked and one translucent material. Its
        // plugin picks the matching handle after this visibility pass.
        cover.transparent = crossed;
        if let Ok(handle) = finishes.get(entity)
            && let Some(mut mat) = materials.get_mut(&handle.0)
        {
            mat.alpha_mode = if crossed {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            };
            mat.base_color.set_alpha(if crossed { 0.13 } else { 1.0 });
        }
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
    fn both_forest_gates_cast_light_and_leave_with_the_region() {
        let mut world = World::new();
        let parent = world.spawn_empty().id();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let ends = [Vec3::Z * 20.0, Vec3::Z * -21.0];
        {
            let mut commands = world.commands();
            let mut draw = Painter::new(&mut commands, parent, &mut meshes, &mut materials);
            for centre in ends {
                draw.landmark(Landmark::Portal, centre, 0.0);
            }
        }
        world.flush();
        let mut lights = world.query::<(&PointLight, &Transform)>();
        for centre in ends {
            let (mut teal, mut amber) = (0, 0);
            for (light, pose) in lights.iter(&world) {
                if centre.distance(pose.translation) < light.range {
                    let color = light.color.to_linear();
                    if color.blue > color.red {
                        teal += 1;
                    } else {
                        amber += 1;
                    }
                }
            }
            assert_eq!((teal, amber), (1, 2));
        }
        world.despawn(parent);
        assert!(lights.iter(&world).next().is_none());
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
