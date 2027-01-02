//! A video's picture on the glass: its light and its colours as they come,
//! put together where they are drawn.
use super::super::worker::reader::Picture;
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::ImageSampler,
    prelude::*,
    render::{
        RenderApp,
        render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat},
    },
    shader::ShaderRef,
};

/// Where the picture of the sheet's video is drawn. It fills its parent.
#[derive(Component)]
pub(in crate::social::media) struct Surface;

pub(super) fn surface(c: &mut Commands, screen: Option<&Screen>) -> Entity {
    let id = c
        .spawn((
            Surface,
            if screen.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(screen) = screen {
        c.entity(id).insert(MaterialNode(screen.film.clone()));
    }
    id
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
pub(in crate::social::media) struct Film {
    /// How far to the right of its middle a colour sample lies, as a share of
    /// the picture.
    #[uniform(0)]
    aside: Vec4,
    #[texture(1)]
    #[sampler(2)]
    bright: Handle<Image>,
    #[texture(3)]
    colour: Handle<Image>,
}

impl UiMaterial for Film {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/social/media/video/film.wesl".into()
    }
}

/// Where pictures are kept for the graphics memory.
pub(super) struct Glass<'a> {
    pub images: &'a mut Assets<Image>,
    pub films: &'a mut Assets<Film>,
}

/// The textures of one video.
pub(super) struct Screen {
    film: Handle<Film>,
    bright: Handle<Image>,
    colour: Handle<Image>,
    size: (u32, u32),
}

fn plane(width: u32, height: u32, data: Vec<u8>, format: TextureFormat) -> Image {
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

impl Screen {
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn film(&self) -> &Handle<Film> {
        &self.film
    }

    /// Shows the next picture. One of the same size goes into the textures
    /// that are there.
    pub fn put(screen: &mut Option<Self>, picture: Picture, glass: &mut Glass<'_>) {
        let Picture { size, mut nv12, .. } = picture;
        let (wide, high) = size;
        let pairs = (wide.div_ceil(2), high.div_ceil(2));
        let light = wide as usize * high as usize;
        // What came was checked to be a picture of this size. Anything else
        // would end the client in the graphics library.
        if nv12.len() != light + pairs.0 as usize * pairs.1 as usize * 2 {
            return;
        }
        let colour = nv12.split_off(light);
        let bright = plane(wide, high, nv12, TextureFormat::R8Unorm);
        let colour = plane(pairs.0, pairs.1, colour, TextureFormat::Rg8Unorm);
        if let Some(screen) = screen.as_ref().filter(|screen| screen.size == size) {
            let _ = glass.images.insert(screen.bright.id(), bright);
            let _ = glass.images.insert(screen.colour.id(), colour);
            return;
        }
        let (bright, colour) = (glass.images.add(bright), glass.images.add(colour));
        // The samples of colour stand over the left ones of light.
        let aside = Vec4::new(0.25 / pairs.0 as f32, 0., 0., 0.);
        let film = glass.films.add(Film {
            aside,
            bright: bright.clone(),
            colour: colour.clone(),
        });
        *screen = Some(Self {
            film,
            bright,
            colour,
            size,
        });
    }
}

pub(super) fn install(app: &mut App) {
    if app.get_sub_app(RenderApp).is_none() || !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "film.wesl");
    app.add_plugins(UiMaterialPlugin::<Film>::default());
}
