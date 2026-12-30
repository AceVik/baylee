//! A seat's mat: the rounded ground its permanents are played on, drawn
//! rather than stretched.
//!
//! The same argument as [`crate::feltmat`], one step smaller. A mat was a
//! 512 × 256 image laid over a board thirteen units wide, which at this
//! camera is about four texels to the physical pixel — so its rim, its lane
//! seams and its corners were all soft, and the owner's word for the whole
//! table was "unsharp". Arithmetic has no resolution: a signed distance and
//! `fwidth` give an edge one pixel wide from any distance, and the corner
//! stops being a fraction of an image and becomes a length in table units,
//! which is the only form in which "less border radius" is a thing anyone can
//! ask for or check.
//!
//! It also buys the thing a texture could not have: the mat of the seat whose
//! turn it is carries a light running round its rim. That is one uniform, not
//! a re-generated image per frame.
//!
//! The **glow** underneath stays a `StandardMaterial` on
//! [`tabletop::glow`](baylee_client_core::tabletop::glow). It is a soft round
//! falloff with no edge in it at all, which is exactly the case a stretched
//! image is good at and a distance field would only make more expensive.

use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// Everything the mat shader reads.
#[derive(Clone, Copy, ShaderType, Debug, PartialEq)]
pub struct MatParams {
    /// The seat's colour in linear RGB, and in `w` how brightly the mat is
    /// drawn at all — `table::zone_brightness` in one number.
    ///
    /// The two used to be a texture and a material tint. They are one vector
    /// now, and the meaning of the brightness moved with them: it scales the
    /// mat's **alpha**, so a seat that has lost fades into the felt instead
    /// of drawing a dark rim over it.
    pub accent: Vec4,
    /// The mat's world size. Every other length here is in the same units,
    /// which is the point of the whole material.
    pub size: Vec2,
    /// The corner radius, in table units:
    /// [`tabletop::MAT_CORNER`](baylee_client_core::tabletop::MAT_CORNER).
    pub corner: f32,
    /// How far in from the edge the coloured rim runs:
    /// [`tabletop::MAT_RIM`](baylee_client_core::tabletop::MAT_RIM).
    pub rim: f32,
    /// 1 while this is the seat whose turn it is, 0 otherwise.
    ///
    /// **The turn, not the question.** `Standing` collapses the two — the
    /// seat being asked outranks the seat whose turn it is, because the mat's
    /// brightness answers "who is everybody waiting for". This answers the
    /// other question, and on any turn where an opponent responds to
    /// something the two have different answers.
    pub on_turn: f32,
    /// Secondary cyan signal while this is the seat being asked.
    pub awaited: f32,
    /// 1 while nobody is sitting in this chair and the house is answering for
    /// them: [`SeatRole::Away`](baylee_client_core::board::SeatRole::Away).
    ///
    /// It breaks the rim into dashes rather than dimming it, because
    /// `table::zone_brightness` already spends the whole 0.22..1.0 range on
    /// what a seat is *doing* — a held chair drawn quieter would be read as a
    /// seat that is merely waiting, or as one that has lost.
    pub held: f32,
    /// Time multiplier for the rim and airborne light. Zero on Low and
    /// under reduced motion, leaving the turn and priority signals lit.
    pub motion: f32,
    /// 1 when this seat's shelf is on the mat's outer edge, 0 when it is on
    /// the centre-facing one:
    /// [`LEDGE_IS_OUTER`](baylee_client_core::layout::LEDGE_IS_OUTER).
    ///
    /// A flag rather than a flipped uv, because only the shelf changes ends.
    /// The lanes run from the centre-facing edge outwards at every seat —
    /// creatures nearest the middle of the table — since that is where the
    /// cards stand, and cards do not turn round because the ink did.
    pub ledge_outer: f32,
    /// Seconds added to the scaled shader clock. Changes only when the
    /// player's pace changes or Bevy wraps its time uniform.
    pub phase_offset: f32,
    /// During a planeswalk only the print fades. The tray and its lines stay.
    pub fade: f32,
}

/// One seat's mat.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct MatMaterial {
    /// The procedural field, functional lane lines and seat signals.
    #[uniform(0)]
    pub params: MatParams,
    /// Authorized artwork for this chair, available only in an admitted match.
    #[texture(1)]
    #[sampler(2)]
    pub artwork: Option<Handle<Image>>,
    /// X selects felt or a print. Y, Z and W give the tile, period and relief.
    #[uniform(3)]
    pub decoration: UVec4,
    /// The 1v1 composition projected into this seat's battlefield (UV origin/span).
    #[uniform(4)]
    pub viewport: Vec4,
    /// The table's shared rank engravings.
    #[texture(5)]
    #[sampler(6)]
    pub engraving: Option<Handle<Image>>,
}

#[cfg(feature = "dev-control")]
impl MatMaterial {
    /// The admitted print is bound on this mesh and its texture is resident.
    pub fn has_loaded_print(&self, images: &Assets<Image>) -> bool {
        (1..=3).contains(&self.decoration.x)
            && self.viewport.is_finite()
            && self.viewport.z > 0.0
            && self.viewport.w > 0.0
            && self
                .artwork
                .as_ref()
                .is_some_and(|art| images.contains(art.id()))
    }
}

impl Material for MatMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/mat.wesl".into()
    }

    /// A mat lies *on* the felt and is mostly a veil over it — the lanes are
    /// alphas in the hundredths — so it blends. The shape is the distance
    /// field's, and the fragments outside it are discarded rather than drawn
    /// transparent, so nothing outside the rounded rectangle reaches the
    /// blend at all.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Where a mat sits in the transparent pass: at its own rung of the
    /// table's ladder, so it is painted before the weather over it and before
    /// the contact shadow of any card lying on it — wherever on the table
    /// that card happens to be, which is the half of it the sort used to get
    /// wrong. See [`table::sort_bias`](crate::table::sort_bias).
    fn depth_bias(&self) -> f32 {
        crate::table::sort_bias(crate::table::ZONE_LIFT)
    }
}

/// Installs the mat material and its shader.
pub struct MatMaterialPlugin;

impl Plugin for MatMaterialPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/mat.wesl");
        app.add_plugins(MaterialPlugin::<MatMaterial>::default());
    }
}
