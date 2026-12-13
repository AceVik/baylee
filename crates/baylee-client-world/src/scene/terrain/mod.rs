//! Blended dirt, moss, paving and the river all use the same forward PBR
//! pass as the buildings. The river clock is Bevy's own render clock.
mod ground;
#[cfg(test)]
mod tests;
mod textures;

use baylee_world_protocol::Zone;
use bevy::{
    asset::embedded_asset,
    ecs::system::SystemParam,
    light::NotShadowCaster,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::{Painter, Patch};

pub(crate) struct TerrainPlugin;
pub(crate) type Surface = ExtendedMaterial<StandardMaterial, Terrain>;

/// Keep the uploaded tiles alive through zone changes. Only exploration
/// populates the cache, so creating a character costs no terrain resources.
#[derive(SystemParam)]
pub(crate) struct TerrainAssets<'w, 's> {
    pub(crate) images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<Surface>>,
    tiles: Local<'s, Option<[Handle<Image>; 3]>>,
}

impl TerrainAssets<'_, '_> {
    pub(crate) fn clear(&mut self) {
        *self.tiles = None;
    }

    fn tiles(&mut self) -> [Handle<Image>; 3] {
        self.tiles
            .get_or_insert_with(|| {
                textures::TILES.map(|tile| self.images.add(textures::load(tile)))
            })
            .clone()
    }
}

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        if app.is_plugin_added::<AssetPlugin>() {
            embedded_asset!(app, "surface.wesl");
            app.add_plugins(MaterialPlugin::<Surface>::default());
        } else {
            // The camera and movement tests mount complete scenes without a GPU.
            app.init_resource::<Assets<Surface>>();
        }
    }
}

#[derive(Component)]
pub(crate) struct River;

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub(crate) struct Terrain {
    #[texture(100)]
    #[sampler(101)]
    grass: Handle<Image>,
    #[texture(102)]
    stone: Handle<Image>,
    #[texture(103)]
    soil: Handle<Image>,
    // x selects the river, y scales its clock.
    #[uniform(104)]
    water: Vec4,
}

impl MaterialExtension for Terrain {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_world/scene/terrain/surface.wesl".into()
    }
}

pub(super) fn flow(mut store: ResMut<Assets<Surface>>, handle: &Handle<Surface>, reduced: bool) {
    let speed = if reduced { 0.0 } else { 1.0 };
    if store
        .get(handle)
        .is_some_and(|s| (s.extension.water.y - speed).abs() > f32::EPSILON)
        && let Some(mut s) = store.get_mut(handle)
    {
        s.extension.water.y = speed;
    }
}

fn surface(draw: &mut Painter, assets: &mut TerrainAssets, mesh: Mesh, terrain: Terrain) -> Entity {
    let material = assets.materials.add(Surface {
        base: StandardMaterial {
            reflectance: if terrain.water.x > 0.0 { 0.34 } else { 0.27 },
            ..default()
        },
        extension: terrain,
    });
    draw.commands
        .spawn((
            Mesh3d(draw.meshes.add(mesh)),
            MeshMaterial3d(material),
            ChildOf(draw.parent),
            Transform::IDENTITY,
            NotShadowCaster,
            Pickable::IGNORE,
        ))
        .id()
}

pub(super) fn paint(draw: &mut Painter, zone: Zone, assets: &mut TerrainAssets) {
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
        grass,
        stone,
        soil,
        water: Vec4::ZERO,
    };
    surface(draw, assets, ground::mesh(zone), terrain.clone());
    if zone == Zone::Town {
        let mut channel = Patch::default();
        channel.floor(
            Vec3::new(0.0, -0.52, -11.0),
            Vec2::new(140.0, 4.0),
            0xff_ff_ff,
        );
        // The two bowls sit just above the water faces in the fountain
        // sculpture. They share the channel's clock and polished material.
        channel.band(Vec3::Y * 0.422, 0.0, 1.31, 80, 0xff_ff_ff);
        channel.band(Vec3::Y * 1.292, 0.0, 0.77, 64, 0xff_ff_ff);
        terrain.water = Vec4::X;
        let id = surface(draw, assets, channel.mesh(), terrain);
        draw.commands.entity(id).insert(River);
    }
}
