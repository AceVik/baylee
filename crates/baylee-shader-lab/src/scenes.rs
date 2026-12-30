//! What each shader is shown: how large it stands on a 3840 × 2160 screen,
//! its uniforms by name, its pictures.
//!
//! The numbers are the ones the client writes at the moment a scene names,
//! read off its Rust; a uniform nobody names here is zero, which is what the
//! client's own `Default` gives. A scene that names a field its shader does
//! not have fails, so a renamed uniform is found here too.

// A list of scenes is as long as it is.
#[allow(clippy::too_many_lines)]
mod lobby;
mod sky;
#[allow(clippy::too_many_lines)]
mod table;

use std::path::PathBuf;

use crate::bench::Corner;
use crate::compose::Set;

/// The values of one uniform, in the order its scalars lie.
#[derive(Clone, Debug)]
pub enum Values {
    /// Floats.
    F(Vec<f32>),
    /// Whole numbers, for the fields that hold bits.
    U(Vec<u32>),
}

/// A picture a shader reads.
#[derive(Clone, Debug)]
pub enum Picture {
    /// A file of the repository, by its path from the root.
    File {
        /// The path.
        path: PathBuf,
        /// Whether its numbers are colours to be made linear.
        colour: bool,
        /// Whether smaller copies of it are read from afar.
        mips: bool,
        /// Whether it repeats past its edge.
        repeats: bool,
    },
    /// Numbers, as the client computes them.
    Numbers {
        /// Texels across and down.
        size: [u32; 2],
        /// Their format.
        format: wgpu::TextureFormat,
        /// How many smaller copies of it follow, itself included.
        levels: u32,
        /// Whether it repeats past its edge.
        repeats: bool,
        /// Row by row.
        bytes: Vec<u8>,
    },
    /// A generated painting with fine and broad detail, where the client
    /// would show a card's art.
    Painting([u32; 2]),
}

/// What a scene is drawn on.
#[derive(Clone, Debug)]
pub enum Shape {
    /// A rectangle facing the eye, `uv` from corner to corner: an interface
    /// node, or a card lying straight under the camera.
    Panel,
    /// The table's slab under the duel's camera, `span` across.
    Slab([f32; 2]),
    /// The same camera over a rectangle lying on the table: its middle, its
    /// half size.
    Lying([f32; 2], [f32; 2]),
    /// A die or its shadow, its corners already projected (`dice`).
    Die(Vec<Corner>),
}

/// How a drawing meets what is under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    /// It covers it.
    Opaque,
    /// Straight alpha.
    Alpha,
    /// Premultiplied alpha.
    Premultiplied,
    /// Added.
    Added,
}

/// One shader at one moment.
#[derive(Clone, Debug)]
pub struct Scene {
    /// Its name on the command line and in the tables.
    pub name: &'static str,
    /// The shader, as `Library` files it.
    pub shader: &'static str,
    /// The constants its pipeline is built with.
    pub constants: Vec<Set>,
    /// How large it stands on a 3840 × 2160 screen.
    pub size: [u32; 2],
    /// How many of them are on the screen in a full moment.
    pub at_once: f64,
    /// It fills the screen whatever the screen's size.
    pub fills: bool,
    /// What it is drawn on.
    pub shape: Shape,
    /// How it is laid over the rest.
    pub blend: Blend,
    /// The shader's clock, seconds.
    pub time: f32,
    /// Its uniforms, `params.field`, or a variable's name for one that is
    /// not a struct.
    pub values: Vec<(&'static str, Values)>,
    /// Its pictures, by variable.
    pub pictures: Vec<(&'static str, Picture)>,
}

impl Scene {
    pub(crate) fn new(name: &'static str, shader: &'static str, size: [u32; 2]) -> Self {
        Self {
            name,
            shader,
            constants: Vec::new(),
            size,
            fills: size == [3840, 2160],
            shape: Shape::Panel,
            at_once: 1.0,
            blend: Blend::Alpha,
            time: 37.25,
            values: Vec::new(),
            pictures: Vec::new(),
        }
    }

    fn constant(mut self, name: &'static str, value: u32) -> Self {
        self.constants.push(Set::Number(name, value));
        self
    }

    pub(crate) fn on(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }

    pub(crate) fn busy(mut self, at_once: f64) -> Self {
        self.at_once = at_once;
        self
    }

    fn sized(mut self, size: [u32; 2]) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn blend(mut self, blend: Blend) -> Self {
        self.blend = blend;
        self
    }

    pub(crate) fn with(mut self, name: &'static str, values: &[f32]) -> Self {
        self.values.push((name, Values::F(values.to_vec())));
        self
    }

    fn bits(mut self, name: &'static str, values: &[u32]) -> Self {
        self.values.push((name, Values::U(values.to_vec())));
        self
    }

    pub(crate) fn picture(mut self, name: &'static str, picture: Picture) -> Self {
        self.pictures.push((name, picture));
        self
    }
}

/// Every scene.
#[must_use]
pub fn all() -> Vec<Scene> {
    let mut all = table::scenes();
    all.extend(sky::scenes());
    all.extend(lobby::scenes());
    all.extend(crate::dice::timed());
    all
}
