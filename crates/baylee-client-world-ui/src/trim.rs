//! One shared, static brass inlay. The field behind the engraving stays clear.
use bevy::{
    asset::embedded_asset,
    prelude::*,
    render::{RenderApp, render_resource::AsBindGroup},
    shader::ShaderRef,
};

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Inlay {
    #[texture(0)]
    #[sampler(1)]
    plate: Handle<Image>,
}
impl UiMaterial for Inlay {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_world_ui/inlay.wesl".into()
    }
}
pub(super) fn install(app: &mut App) {
    if app.get_sub_app(RenderApp).is_none() || !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "inlay.wesl");
    app.add_plugins(UiMaterialPlugin::<Inlay>::default())
        .add_systems(PostUpdate, mount.before(bevy::ui::UiSystems::Prepare));
}
fn mount(
    mut cmd: Commands,
    frames: Query<Entity, Added<crate::AdventureFrame>>,
    art: Res<crate::icons::ItemArt>,
    mut materials: ResMut<Assets<Inlay>>,
    mut handle: Local<Option<Handle<Inlay>>>,
) {
    for frame in &frames {
        let trim = handle.get_or_insert_with(|| {
            materials.add(Inlay {
                plate: art.plaque.clone(),
            })
        });
        cmd.entity(frame).insert(MaterialNode(trim.clone()));
    }
}
