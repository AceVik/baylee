//! All planting in a region shares one masked material and a faded version
//! for trees between the hero and the camera. The CPU only changes handles
//! on an occlusion transition, or updates the uniform for reduced motion.

use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::super::{Cover, MotionSettings, Painter, matte};
use super::{Planting, atlas};

type Leaves = ExtendedMaterial<StandardMaterial, Wind>;

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
struct Wind {
    #[uniform(100)]
    strength: Vec4,
}

impl MaterialExtension for Wind {
    fn vertex_shader() -> ShaderRef {
        "embedded://baylee_client_world/scene/garden/wind.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        Self::vertex_shader()
    }
}

pub(crate) struct GardenPlugin;

impl Plugin for GardenPlugin {
    fn build(&self, app: &mut App) {
        if app.is_plugin_added::<AssetPlugin>() {
            embedded_asset!(app, "wind.wesl");
            app.add_plugins(MaterialPlugin::<Leaves>::default());
        } else {
            app.init_resource::<Assets<Leaves>>();
        }
        app.add_systems(PostUpdate, dress);
    }
}

fn dress(
    settings: Res<MotionSettings>,
    mut images: ResMut<Assets<Image>>,
    mut leaves: ResMut<Assets<Leaves>>,
    mut handles: Local<Option<[Handle<Leaves>; 2]>>,
    mut plants: Query<(&mut MeshMaterial3d<Leaves>, Option<&Cover>)>,
) {
    if plants.is_empty() {
        *handles = None;
        return;
    }
    let strength = if settings.reduced {
        Vec4::ZERO
    } else {
        Vec4::X
    };
    let pair = handles.get_or_insert_with(|| {
        let atlas = images.add(atlas::atlas());
        [false, true].map(|faded| {
            let mut base = StandardMaterial {
                base_color_texture: Some(atlas.clone()),
                alpha_mode: if faded {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Mask(0.39)
                },
                perceptual_roughness: 0.79,
                ..matte()
            };
            if faded {
                base.base_color.set_alpha(0.07);
            }
            leaves.add(Leaves {
                base,
                extension: Wind { strength },
            })
        })
    });
    for handle in pair.iter() {
        if leaves
            .get(handle)
            .is_some_and(|m| m.extension.strength != strength)
            && let Some(mut mat) = leaves.get_mut(handle)
        {
            mat.extension.strength = strength;
        }
    }
    for (mut handle, cover) in &mut plants {
        let faded = cover.is_some_and(|c| c.transparent);
        let target = &pair[usize::from(faded)];
        if handle.0 != *target {
            handle.0.clone_from(target);
        }
    }
}

pub(in crate::scene) fn bed(draw: &mut Painter, plants: Planting, at: Vec3) -> Entity {
    let reduced = plants.proxy(at);
    let fine = draw.meshes.add(plants.mesh());
    let mut entity = draw.commands.spawn((
        Mesh3d(fine.clone()),
        MeshMaterial3d::<Leaves>::default(),
        Transform::from_translation(at),
        ChildOf(draw.parent),
        Pickable::IGNORE,
    ));
    if let Some((mesh, bounds)) = reduced {
        entity.insert(crate::scene::lod::Detail::new(
            fine,
            draw.meshes.add(mesh),
            Some(bounds),
        ));
    }
    entity.id()
}

pub(in crate::scene) fn canopy(
    draw: &mut Painter,
    plants: Planting,
    at: Vec3,
    radius: f32,
    height: f32,
) {
    let tree = bed(draw, plants, at);
    draw.commands.entity(tree).insert(Cover {
        radius,
        height,
        transparent: false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_atlas_per_visit_with_independent_fades_and_live_reduced_motion() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, GardenPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<MotionSettings>();
        let [a, b] = [true, false].map(|transparent| {
            app.world_mut()
                .spawn((
                    MeshMaterial3d::<Leaves>::default(),
                    Cover {
                        radius: 1.0,
                        height: 3.0,
                        transparent,
                    },
                ))
                .id()
        });
        app.update();
        let material = |app: &App, id| {
            app.world()
                .get::<MeshMaterial3d<Leaves>>(id)
                .unwrap()
                .0
                .id()
        };
        let masked = material(&app, b);
        assert_ne!(material(&app, a), masked);
        app.world_mut().resource_mut::<MotionSettings>().reduced = true;
        app.world_mut().get_mut::<Cover>(a).unwrap().transparent = false;
        app.update();
        assert_eq!(material(&app, a), masked);
        assert_eq!(app.world().resource::<Assets<Image>>().len(), 1);
        let assets = app.world().resource::<Assets<Leaves>>();
        assert_eq!(assets.len(), 2);
        for (_, m) in assets.iter() {
            assert_eq!(m.extension.strength, Vec4::ZERO);
        }
    }

    #[test]
    fn wind_displacement_validates_for_both_vertex_passes() {
        let source = include_str!("wind.wesl");
        let body = source
            .split_once("@group(constants::MATERIAL_BIND_GROUP)")
            .unwrap()
            .1
            .split_once("@vertex")
            .unwrap()
            .0;
        let module = naga::front::wgsl::parse_str(&format!("@group(3) {body}")).unwrap();
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("wind in colour and shadow passes");
    }
}
