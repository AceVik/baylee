//! Cached preview materials. Cropping and decoration never touch the full photos.
use crate::lobby::LobbyState;
use baylee_client_core::memorial::PHOTOS;
use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(crate) struct PreviewMaterial {
    #[uniform(0)]
    focal: Vec4,
    #[texture(1)]
    #[sampler(2)]
    photo: Handle<Image>,
}
impl UiMaterial for PreviewMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/shaders/memorial_preview.wesl".into()
    }
}
#[derive(Resource, Default)]
struct Previews {
    images: Option<[Handle<Image>; PHOTOS]>,
    materials: [Option<Handle<PreviewMaterial>>; PHOTOS],
}
#[derive(Component)]
pub(super) struct Photo;

pub(super) struct PreviewPlugin;
impl Plugin for PreviewPlugin {
    fn build(&self, app: &mut App) {
        if app.world().contains_resource::<AssetServer>() {
            app.add_plugins(UiMaterialPlugin::<PreviewMaterial>::default())
                .init_resource::<Previews>()
                .add_systems(Update, show.after(super::album::sync));
        }
    }
}
// The same object-position anchors are used by the website. Keep eyes and ears in frame.
const FOCAL: [(f32, f32); PHOTOS] = [
    (0.5, 0.57),
    (0.5, 0.6),
    (0.47, 0.53),
    (0.48, 0.5),
    (0.5, 0.56),
    (0.45, 0.5),
    (0.61, 0.54),
    (0.43, 0.64),
    (0.5, 0.58),
    (0.5, 0.54),
];
/// Keep the displayed preview until its replacement is ready. Request the
/// small album together on first use so moving in either direction stays local.
fn show(
    mut commands: Commands,
    state: Res<LobbyState>,
    server: Res<AssetServer>,
    mut previews: ResMut<Previews>,
    mut materials: ResMut<Assets<PreviewMaterial>>,
    targets: Query<(Entity, Option<&MaterialNode<PreviewMaterial>>), With<Photo>>,
) {
    let Ok((entity, current)) = targets.single() else {
        return;
    };
    let photo = state.memorial.photo;
    if previews.images.is_none() {
        previews.images = Some(std::array::from_fn(|i| {
            server.load(format!("memorial/baylee-{}.jpg", i + 1))
        }));
    }
    let Some(images) = previews.images.as_ref() else {
        return;
    };
    let image = images[photo].clone();
    if !server.is_loaded_with_dependencies(image.id()) {
        return;
    }
    let material = previews.materials[photo].clone().unwrap_or_else(|| {
        let (x, y) = FOCAL[photo];
        let material = materials.add(PreviewMaterial {
            focal: Vec4::new(x, y, 12.0, 0.15),
            photo: image,
        });
        previews.materials[photo] = Some(material.clone());
        material
    });
    if current.is_none_or(|current| current.0 != material) {
        commands.entity(entity).try_insert(MaterialNode(material));
    }
}
