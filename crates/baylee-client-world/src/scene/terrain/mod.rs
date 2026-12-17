//! Blended dirt, moss, paving and the river all use the same forward PBR
//! pass as the buildings. The river clock is Bevy's own render clock.
mod distance;
mod ground;
mod roads;
pub(in crate::scene) use ground::compact_distance;
pub use roads::map_roads;
pub(in crate::scene) use roads::trail_distance;
#[cfg(test)]
mod tests;
mod textures;

use baylee_world_protocol::{Footprint, Point, Snapshot, Zone};
use bevy::{
    asset::embedded_asset,
    ecs::system::SystemParam,
    light::NotShadowCaster,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::{Painter, Patch, shore};

pub(crate) struct TerrainPlugin;
pub(crate) type Surface = ExtendedMaterial<StandardMaterial, Terrain>;

/// Keep the uploaded tiles alive through zone changes. Only exploration
/// populates the cache, so creating a character costs no terrain resources.
#[derive(SystemParam)]
pub(crate) struct TerrainAssets<'w, 's> {
    pub(crate) images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<Surface>>,
    tiles: Local<'s, Option<[Handle<Image>; 3]>>,
    waves: Local<'s, Option<Handle<Image>>>,
}

impl TerrainAssets<'_, '_> {
    pub(crate) fn clear(&mut self) {
        *self.tiles = None;
        *self.waves = None;
    }

    fn tiles(&mut self) -> [Handle<Image>; 3] {
        self.tiles
            .get_or_insert_with(|| {
                textures::TILES.map(|tile| self.images.add(textures::load(tile)))
            })
            .clone()
    }

    fn ripple_tile(&mut self) -> Handle<Image> {
        self.waves
            .get_or_insert_with(|| self.images.add(textures::ripples()))
            .clone()
    }
}

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        super::magic::install(app);
        app.add_systems(
            Update,
            crate::camera::breeze
                .after(crate::mount)
                .run_if(crate::active),
        );
        if app.is_plugin_added::<AssetPlugin>() {
            embedded_asset!(app, "surface.wesl");
            app.add_plugins(MaterialPlugin::<Surface>::default());
        } else {
            // The camera and movement tests mount complete scenes without a GPU.
            app.init_resource::<Assets<Surface>>();
        }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub(crate) struct Terrain {
    #[texture(100)]
    #[sampler(101)]
    // Grass on land. The water material reuses this binding for its
    // shorter linear tile with wave heights and slopes.
    detail: Handle<Image>,
    #[texture(102)]
    stone: Handle<Image>,
    #[texture(103)]
    soil: Handle<Image>,
    // Surface (-1 vault, 0 land, 1 canal, 2 pools, 3 sea), clock, biome.
    // Only the canal reuses zw for its outfall spacing.
    #[uniform(104)]
    water: Vec4,
    #[uniform(104)]
    boat: Vec4,
    #[uniform(104)]
    wake: Vec4,
    #[uniform(104)]
    tint: Vec4,
}

impl MaterialExtension for Terrain {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_world/scene/terrain/surface.wesl".into()
    }
}

pub(super) fn flow(store: &mut Assets<Surface>, handle: &Handle<Surface>, reduced: bool) {
    let speed = if reduced { 0.0 } else { 1.0 };
    if store
        .get(handle)
        .is_some_and(|s| (s.extension.water.y - speed).abs() > f32::EPSILON)
        && let Some(mut s) = store.get_mut(handle)
    {
        s.extension.water.y = speed;
    }
}

fn surface(
    draw: &mut Painter,
    assets: &mut TerrainAssets,
    mesh: Handle<Mesh>,
    terrain: Terrain,
) -> Entity {
    let material = assets.materials.add(Surface {
        base: StandardMaterial {
            reflectance: if terrain.water.x > 0.0 { 0.34 } else { 0.27 },
            ..default()
        },
        extension: terrain,
    });
    draw.commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            ChildOf(draw.parent),
            Transform::IDENTITY,
            NotShadowCaster,
            Pickable::IGNORE,
        ))
        .id()
}

pub(super) fn paint(
    draw: &mut Painter,
    zone: Zone,
    snapshot: &Snapshot,
    assets: &mut TerrainAssets,
) {
    let [grass, stone, soil] = assets.tiles();
    draw.inlay = Some(draw.materials.add(StandardMaterial {
        base_color_texture: Some(stone.clone()),
        // Bring the dark stone to about unit gain; keep all local variation.
        base_color: Color::linear_rgb(4.25, 4.93, 5.86),
        perceptual_roughness: 0.58,
        metallic: 0.26,
        ..super::matte()
    }));
    let mut terrain = Terrain {
        detail: grass,
        stone,
        soil,
        water: match zone {
            Zone::Dungeon => -Vec4::X,
            Zone::Frost => Vec4::Z,
            Zone::Gorge => 2. * Vec4::Z,
            Zone::Bloom => 3. * Vec4::Z,
            Zone::Summit => 4. * Vec4::Z,
            _ => Vec4::ZERO,
        },
        boat: Vec4::ZERO,
        wake: Vec4::ZERO,
        // RGB adapts the shared material to the local rock and grasses.
        // Alpha scales surface moisture without a second texture set.
        tint: match zone {
            Zone::Meadow => Vec4::new(1.38, 1.08, 0.70, 0.53),
            Zone::Fen => Vec4::new(0.66, 1.04, 1.21, 1.58),
            Zone::Ridge => Vec4::new(0.64, 0.51, 0.54, 0.25),
            Zone::Frost => Vec4::new(1., 1., 1., 0.71),
            Zone::Gorge => Vec4::new(1., 1., 1., 0.13),
            Zone::Bloom => Vec4::new(1., 1., 1., 1.17),
            Zone::Summit => Vec4::new(1., 1., 1., 1.35),
            Zone::Capital => Vec4::new(1.37, 1.20, 0.98, 0.62),
            Zone::Harbor => Vec4::new(1.04, 1.08, 1.17, 1.24),
            _ => Vec4::ONE,
        },
    };
    let expanded = snapshot.routes.radius(zone) > Point::COMPACT;
    let [fine, coarse] = ground::meshes(zone, expanded).map(|mesh| draw.meshes.add(mesh));
    let land = surface(draw, assets, fine.clone(), terrain.clone());
    draw.commands
        .entity(land)
        .insert(super::lod::Detail::new(fine, coarse, None));
    distance::paint(draw, zone, expanded);
    let mut channel = Patch::default();
    match zone {
        Zone::Town => {
            channel.floor(
                Vec3::new(0.0, shore::LEVEL, -11.0),
                Vec2::new(ground::EXTENT * 2., 4.0),
                0xff_ff_ff,
            );
            // The two bowls sit just above the water faces in the fountain
            // sculpture. They share the channel's clock and polished material.
            channel.band(Vec3::Y * shore::POOL, 0.0, 1.31, 80, 0xff_ff_ff);
            channel.band(Vec3::Y * 1.292, 0.0, 0.77, 64, 0xff_ff_ff);
            shore::streams(&mut channel);
            terrain.water = Vec4::new(1., 0., shore::FIRST, shore::SPACING);
            terrain.boat = shore::BOAT.origin.extend(shore::BOAT.speed);
            terrain.wake = shore::BOAT.swing.extend(0.);
        }
        Zone::Harbor => {
            let depth = ground::EXTENT - ground::QUAY;
            channel.floor(
                Vec3::new(0., shore::LEVEL, ground::QUAY + depth * 0.5),
                Vec2::new(ground::EXTENT * 2., depth),
                0xff_ff_ff,
            );
            terrain.water.x = 3.;
        }
        Zone::Fen | Zone::Gorge | Zone::Bloom => {
            let mut wet = false;
            for &obstacle in &snapshot.obstacles {
                if let Footprint::Rect { min, max } = obstacle {
                    let a = crate::ground(min);
                    let b = crate::ground(max);
                    channel.floor((a + b) * 0.5 + Vec3::Y * 0.04, (b - a).xz(), 0xff_ff_ff);
                    wet = true;
                }
            }
            if !wet {
                return;
            }
            terrain.water.x = 2.;
        }
        _ => return,
    }
    terrain.detail = assets.ripple_tile();
    let mesh = draw.meshes.add(channel.mesh());
    surface(draw, assets, mesh, terrain);
}
