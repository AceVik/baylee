//! What the camera of the window drew last, kept on the graphics card.
//!
//! The camera draws into the same texture in every frame, and until the next
//! one begins the last picture is still in it. So nothing is copied while
//! nothing moves: only the texture is remembered, and in the frame a page
//! changes it is copied before anything is drawn into it again. Nothing of it
//! ever comes back to the processor.

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    CommandEncoderDescriptor, Extent3d, Texture, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::texture::GpuImage;
use bevy::render::view::ViewTarget;
use bevy::render::{Render, RenderApp, RenderSystems};

/// The camera whose last picture is remembered.
#[derive(Component, ExtractComponent, Clone, Copy)]
#[extract_app(RenderApp)]
pub(in crate::lobby) struct Remembered;

/// The picture the last frame is asked into, and how often one was asked for.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(RenderApp)]
pub(crate) struct Wanted {
    picture: Handle<Image>,
    asked: u32,
}

impl Wanted {
    pub(super) fn ask(&mut self, picture: Handle<Image>) {
        self.picture = picture;
        self.asked = self.asked.wrapping_add(1);
    }

    /// The picture is held by the nodes that show it, and by nobody else.
    pub(super) fn done(&mut self) {
        self.picture = Handle::default();
    }

    pub(in crate::lobby) fn holds(&self) -> bool {
        self.picture != Handle::default()
    }
}

/// The texture the last frame lies in, and which question was answered last.
#[derive(Resource, Default)]
struct Last {
    texture: Option<Texture>,
    answered: u32,
}

pub(in crate::lobby) fn install(app: &mut App) {
    if app.get_sub_app(RenderApp).is_none() {
        return;
    }
    app.init_resource::<Wanted>()
        .add_plugins((
            ExtractComponentPlugin::<Remembered>::default(),
            ExtractResourcePlugin::<Wanted>::default(),
        ))
        .add_systems(PostUpdate, know);
    app.sub_app_mut(RenderApp)
        .init_resource::<Last>()
        .add_systems(
            Render,
            (
                copy.in_set(RenderSystems::PrepareBindGroups),
                remember
                    .after(RenderSystems::Render)
                    .before(RenderSystems::PostCleanup),
            ),
        );
}

/// A picture as large as the window, with nothing in it: until something is
/// copied into it, it is clear glass.
pub(super) fn empty(window: &Window) -> Image {
    let size = Extent3d {
        width: window.physical_width().max(1),
        height: window.physical_height().max(1),
        depth_or_array_layers: 1,
    };
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    image
}

/// A camera that has just come and is not remembered yet.
type NewCamera = (Added<Camera>, Without<Remembered>);

/// The camera of a table is remembered like the lobby's own: whoever draws
/// into the window.
fn know(mut commands: Commands, cameras: Query<(Entity, &RenderTarget), NewCamera>) {
    for (camera, target) in &cameras {
        if matches!(target, RenderTarget::Window(_)) {
            commands.entity(camera).try_insert(Remembered);
        }
    }
}

/// Remembers where this frame was drawn: by the camera that drew last.
fn remember(
    views: Query<(&ViewTarget, &ExtractedCamera), With<Remembered>>,
    mut last: ResMut<Last>,
) {
    let now = views
        .iter()
        .max_by_key(|(_, camera)| camera.order)
        .map(|(view, _)| view.main_texture());
    if last.texture.as_ref().map(Texture::id) != now.map(Texture::id) {
        last.texture = now.cloned();
    }
}

/// Copies the last frame into the picture that was asked for, before this
/// frame is drawn. A window that has changed its size since leaves it clear.
fn copy(
    wanted: Res<Wanted>,
    images: Res<RenderAssets<GpuImage>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut last: ResMut<Last>,
) {
    if last.answered == wanted.asked {
        return;
    }
    last.answered = wanted.asked;
    let (Some(from), Some(to)) = (&last.texture, images.get(&wanted.picture)) else {
        return;
    };
    let format = |texture: &Texture| texture.format().remove_srgb_suffix();
    if from.size() != to.texture.size() || format(from) != format(&to.texture) {
        return;
    }
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
        label: Some("the page one leaves"),
    });
    encoder.copy_texture_to_texture(
        from.as_image_copy(),
        to.texture.as_image_copy(),
        from.size(),
    );
    queue.submit([encoder.finish()]);
}
