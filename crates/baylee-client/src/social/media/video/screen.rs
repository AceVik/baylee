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
pub(crate) struct Film {
    /// How far to the right of its middle a colour sample lies, as a share of
    /// the picture, and how bright the picture is.
    #[uniform(0)]
    aside: Vec4,
    /// Where the part of the picture that is shown begins, and how large it
    /// is, in shares of it.
    #[uniform(0)]
    part: Vec4,
    #[texture(1)]
    #[sampler(2)]
    bright: Handle<Image>,
    #[texture(3)]
    colour: Handle<Image>,
    size: (u32, u32),
}

/// The whole picture as it is.
const WHOLE: Vec4 = Vec4::new(0., 0., 1., 1.);

impl Film {
    /// Lines and the pixels in each.
    #[allow(clippy::cast_precision_loss)] // a picture's pixels
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.size.0 as f32, self.size.1 as f32)
    }

    /// Shows a part of it, or all of it, and darker than it is or not. Says
    /// whether that is something else than before, without which it need not
    /// be written.
    pub fn shows(&self, part: Option<Rect>, light: f32) -> Option<Self> {
        let part = part.map_or(WHOLE, |part| {
            let (from, size) = (part.min / self.size(), part.size() / self.size());
            Vec4::new(from.x, from.y, size.x, size.y)
        });
        // One that is seen as in a mirror stays so.
        let part = if self.part.z < 0. {
            Vec4::new(1. - part.x, part.y, -part.z, part.w)
        } else {
            part
        };
        let mut next = self.clone();
        (next.part, next.aside.y) = (part, light);
        (next.part != self.part || next.aside != self.aside).then_some(next)
    }
}

impl UiMaterial for Film {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/social/media/video/film.wesl".into()
    }
}

/// Where pictures are kept for the graphics memory.
pub(in crate::social) struct Glass<'a> {
    pub images: &'a mut Assets<Image>,
    pub films: &'a mut Assets<Film>,
}

/// The textures of one video.
pub(in crate::social) struct Screen {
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
    /// that are there, and one of another into the film that is there.
    pub fn put(screen: &mut Option<Self>, picture: Picture, glass: &mut Glass<'_>) {
        Self::show(screen, picture, glass, false);
    }

    /// The same, as in a mirror.
    pub fn mirror(screen: &mut Option<Self>, picture: Picture, glass: &mut Glass<'_>) {
        Self::show(screen, picture, glass, true);
    }

    fn show(screen: &mut Option<Self>, picture: Picture, glass: &mut Glass<'_>, mirrors: bool) {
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
        let aside = 0.25 / pairs.0 as f32;
        let part = if mirrors {
            Vec4::new(1., 0., -1., 1.)
        } else {
            WHOLE
        };
        let mut film = Film {
            aside: Vec4::new(aside, 1., 0., 0.),
            part,
            bright: bright.clone(),
            colour: colour.clone(),
            size,
        };
        // Whoever draws it goes on with the same one.
        let old = screen.take().map(|screen| screen.film);
        let film = match old {
            Some(old) => {
                if let Some(was) = glass.films.get(&old) {
                    (film.part, film.aside.y) = (was.part, was.aside.y);
                }
                let _ = glass.films.insert(old.id(), film);
                old
            }
            None => glass.films.add(film),
        };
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

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(size: (u32, u32)) -> Picture {
        Picture {
            ms: 0,
            size,
            nv12: vec![128; (size.0 * size.1 * 3 / 2) as usize],
        }
    }

    /// Whoever draws a call keeps the film while the line changes its size.
    #[test]
    fn a_film_outlives_the_size_of_its_pictures() {
        let (mut images, mut films) = (Assets::default(), Assets::default());
        let glass = &mut Glass {
            images: &mut images,
            films: &mut films,
        };
        let mut screen = None;
        Screen::put(&mut screen, picture((640, 360)), glass);
        let film = screen.as_ref().unwrap().film().clone();
        let part = Rect::new(64., 0., 576., 360.);
        let next = glass.films.get(&film).unwrap().shows(Some(part), 0.5);
        let next = next.unwrap();
        assert!(next.shows(Some(part), 0.5).is_none(), "nothing new");
        glass.films.insert(film.id(), next).unwrap();
        Screen::put(&mut screen, picture((320, 180)), glass);
        assert_eq!(screen.as_ref().unwrap().film(), &film);
        let now = glass.films.get(&film).unwrap();
        assert_eq!(now.size(), Vec2::new(320., 180.));
        assert_eq!(now.part, Vec4::new(0.1, 0., 0.8, 1.));
        assert!((now.aside.y - 0.5).abs() < 1e-6);
        // One that is too short for its size changes nothing.
        let mut broken = picture((320, 180));
        broken.nv12.pop();
        Screen::put(&mut screen, broken, glass);
        assert_eq!(glass.films.iter().count(), 1);
    }

    #[test]
    fn a_mirror_shows_the_same_part_the_other_way_round() {
        let (mut images, mut films) = (Assets::default(), Assets::default());
        let glass = &mut Glass {
            images: &mut images,
            films: &mut films,
        };
        let mut screen = None;
        Screen::mirror(&mut screen, picture((640, 360)), glass);
        let film = glass.films.get(screen.as_ref().unwrap().film()).unwrap();
        assert_eq!(film.part, Vec4::new(1., 0., -1., 1.));
        assert!(film.shows(None, 1.).is_none());
        let part = film.shows(Some(Rect::new(0., 0., 320., 360.)), 1.);
        assert_eq!(part.unwrap().part, Vec4::new(1., 0., -0.5, 1.));
    }
}
