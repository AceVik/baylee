//! A painting the browser decodes, put on the graphics card from there.
//!
// PLATFORM(browser): a painting of 3840 × 2160 that the client decodes passes
// through its memory as 25 MB of RGB and again as 33 MB of RGBA, and a page
// never gives back what its memory once grew to. The browser decodes it beside
// that memory and copies its picture into the texture.

use std::cell::RefCell;
use std::io;
use std::sync::Arc;

use baylee_avif::browser::paint::{caught, copy, is_clean};
use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, AssetPath, LoadContext, RenderAssetUsages};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::renderer::{RenderDevice, RenderGraph, RenderGraphSystems};
use bevy::render::texture::GpuImage;
use send_wrapper::SendWrapper;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::{Array, Promise, Uint8Array};
use web_sys::{
    Blob, BlobPropertyBag, ColorSpaceConversion, ImageBitmap, ImageBitmapOptions, PremultiplyAlpha,
};

/// How the name of such a painting ends. It is an ending of its own, so every
/// other picture goes to Bevy's loader as before.
const ENDING: &str = "browser.webp";

/// Paintings that are decoded and wait for their texture. The wasm has one
/// thread, and the browser's objects belong to it.
#[derive(Resource, Clone)]
struct Easel {
    server: AssetServer,
    pictures: Arc<SendWrapper<RefCell<Vec<(AssetPath<'static>, ImageBitmap)>>>>,
}

/// Loads a painting without ever holding its pixels.
#[derive(TypePath)]
struct Painting(Easel);

impl AssetLoader for Painting {
    type Asset = Image;
    type Settings = ();
    type Error = io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        (): &(),
        context: &mut LoadContext<'_>,
    ) -> io::Result<Image> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let picture = decoded(&bytes).await.map_err(|error| {
            io::Error::other(format!("the browser decodes no picture: {error:?}"))
        })?;
        let size = Extent3d {
            width: picture.width(),
            height: picture.height(),
            depth_or_array_layers: 1,
        };
        let mut image = Image::new_uninit(
            size,
            TextureDimension::D2,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        // What WebGPU asks of a texture it copies a picture into.
        image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
        let path = context.path().clone_owned();
        self.0.pictures.borrow_mut().push((path, picture));
        Ok(image)
    }

    fn extensions(&self) -> &[&str] {
        &[ENDING]
    }
}

/// The picture in `bytes`, its colours as they are written.
async fn decoded(bytes: &[u8]) -> Result<ImageBitmap, JsValue> {
    let kind = BlobPropertyBag::new();
    kind.set_type("image/webp");
    let file =
        Blob::new_with_u8_array_sequence_and_options(&Array::of1(&Uint8Array::from(bytes)), &kind)?;
    let options = ImageBitmapOptions::new();
    options.set_color_space_conversion(ColorSpaceConversion::None);
    options.set_premultiply_alpha(PremultiplyAlpha::None);
    let window = web_sys::window().ok_or("no window")?;
    let picture = window.create_image_bitmap_with_blob_and_image_bitmap_options(&file, &options)?;
    JsFuture::from(picture).await?.dyn_into()
}

/// Render-world system: copies each painting into its texture once there is
/// one, before the frame that first shows it is drawn, and lets it go. One the
/// device refuses stays dark; the film goes over it all the same.
fn hang(easel: Res<Easel>, images: Res<RenderAssets<GpuImage>>, device: Res<RenderDevice>) {
    easel.pictures.borrow_mut().retain(|(path, picture)| {
        let Some(id) = easel.server.get_path_id(path) else {
            // Nobody wants it any more.
            picture.close();
            return false;
        };
        let Some(image) = images.get(id.typed::<Image>()) else {
            return true;
        };
        match copied(&device, picture, image) {
            Ok(told) => {
                let path = path.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    if !is_clean(told).await {
                        warn!("the graphics device refuses the painting {path}");
                    }
                });
            }
            Err(error) => warn!("the painting {path} cannot be copied: {error:?}"),
        }
        picture.close();
        false
    });
}

/// Orders the copy, and answers what tells whether the device took it.
fn copied(
    device: &RenderDevice,
    picture: &ImageBitmap,
    image: &GpuImage,
) -> Result<Promise, JsValue> {
    let device = device.wgpu_device().as_webgpu().ok_or("no WebGPU device")?;
    let texture = image.texture.as_webgpu().ok_or("no WebGPU texture")?;
    let size = (picture.width(), picture.height());
    let ((), told) = caught(device, || copy(device, picture, texture, size))?;
    Ok(told)
}

/// Installs the loader, and the hanging where there is a renderer.
pub(in super::super) fn install(app: &mut App) {
    let easel = Easel {
        server: app.world().resource::<AssetServer>().clone(),
        pictures: Arc::new(SendWrapper::new(RefCell::default())),
    };
    app.register_asset_loader(Painting(easel.clone()));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .insert_resource(easel)
            .add_systems(RenderGraph, hang.in_set(RenderGraphSystems::Begin));
    }
}
