//! Smoked glass over animated elemental strata, with the dial in the middle.
//! Analytic reflections and caustics keep the surface in one opaque pass;
//! card art stays unlit and independent of the eased day/night exposure.

use baylee_client_core::feltcut::{self, CutField};
use baylee_client_core::feltveins::VeinTable;
use baylee_client_core::feltwarp::{self, WarpField};
use baylee_client_core::tabletop;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::image::ImageSampler;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    TextureDimension, TextureFormat,
};
use bevy::shader::{ShaderDefVal, ShaderRef};

use crate::beside::Beside;
use crate::tilenoise::TileNoise;

/// Everything the felt shader needs.
#[derive(Clone, Copy, ShaderType, Debug, Default)]
pub struct FeltParams {
    /// The phase lamp: `rgb` its colour, `w` how much of it there is.
    ///
    /// Straight out of [`tabletop::phase_light`], eased rather than snapped —
    /// the rail runs all the way round the table and a step boundary that
    /// changed it in one frame would read as a flash.
    pub wash: Vec4,
    /// Where that light enters the rail: `xy` a point on the active seat's
    /// own edge in table space, `zw` the direction it travels from there.
    ///
    /// This is what keeps the signal honest at more than two seats. "Warm at
    /// one end, cool at the other" cannot be a property of a *ring*; it is a
    /// property of whose turn it is, and it moves.
    pub source: Vec4,
    /// The light the room is in: `rgb` a multiplier on the table's own
    /// colour, `w` how much of it arrives.
    ///
    /// Written by [`crate::sky::light_the_table`] out of the same eased
    /// [`SkyPhase`](baylee_client_core::sky::SkyPhase) the sky itself is
    /// drawn from, which is what makes the day/night change one movement:
    /// nothing here knows a transition is happening, and the table follows
    /// the sky because both read the same number.
    pub ambient: Vec4,
    /// How hard the first four flames of the firewheel burn, 0 to 1: white,
    /// blue, black, red.
    ///
    /// Out of [`baylee_client_core::firewheel::strength`], eased rather than
    /// snapped — a flame that grows over a second and a half is a fire being
    /// fed, and one that jumps is a signal.
    pub flames: Vec4,
    /// `x` green's strength; `yz` **screen-up in table space**; `w` spare.
    ///
    /// Screen-up is one direction for all five and not each flame's own
    /// radius, which is the difference between five candles seen from one
    /// chair and a sun glyph. It is the local seat's inward direction, so it
    /// is right at four seats and at eight as well as at a duel.
    pub flames_tail: Vec4,
    /// The slab's world size, which is how the shader turns a point on the
    /// table into a point in the cloth.
    ///
    /// The shader works from the world position and this, rather than from
    /// the mesh's own uv: a uv origin is a convention of whichever builder
    /// made the mesh, and guessing it wrong mirrors the whole field — which a
    /// duel, symmetric about both axes, would not show.
    pub span: Vec2,
    /// The corner radius the mesh was cut with, so the rail follows the same
    /// racetrack the slab does.
    pub corner: f32,
    /// How wide the padded rail runs, in table units.
    pub rail: f32,
    /// The clock the pulse runs on: [`MOVING`](crate::cardmat::MOVING) or
    /// [`STILL`](crate::cardmat::STILL).
    ///
    /// The same two values the cards use, and deliberately the same
    /// constants: a table that kept moving while every card on it held still
    /// would make the setting look broken.
    pub motion: f32,
    /// How hard the lamp burns at full energy.
    pub gain: f32,
    /// How thick the slab is, so the apron can be shaded down its height.
    pub thickness: f32,
    /// How many seats stand on the dial (0 to 8): the jewels drawn.
    pub seats: f32,
    /// 1 where the channels are drawn from straight above and without their
    /// caustics (`Effects::carved` is off, which is effects `Low`); 0, and
    /// so every material nothing has written yet, is the carved table.
    pub flat: f32,
    /// Per-duel domain offset, orientation, and scale of the vascular pattern.
    pub pattern: Vec4,
    /// Where each cellular field's cells sit in [`FeltMaterial::veins`]: the
    /// texel offset of the trunk field in `xy`, of the capillary field in
    /// `zw` (`baylee_client_core::feltveins::VeinTable::offsets`).
    pub veins: Vec4,
    /// The dial's two hands as table-space vectors (DESIGN-v7 §3.2): the turn
    /// hand in `xy`, the priority hand in `zw`. Written by
    /// [`crate::dial::turn_the_dial`] only while one moves.
    pub hands: Vec4,
    /// `x` the priority hand's length (0 retracted), `y` whether it points at
    /// me, `z`/`w` when the turn and the priority hand last arrived, on the
    /// shader's clock (the tip lights fade from there).
    pub dial: Vec4,
    /// `x` when the hub last pulsed, `y` which light: 1 ivory (the turn came
    /// to me), 2 teal (priority did), 0 none; `z` the dial's scale
    /// (`baylee_client_core::dial::scale_for`, eased; 0 reads as 1).
    pub pulse: Vec4,
    /// Every seat's jewel direction, two per vector (`xy`, `zw`).
    pub jewels: [Vec4; 4],
    /// Every seat's jewel colour in `rgb` (display-referred); `a` 1 at the
    /// table, 0.4 left the game, plus 2 while choosing an opening hand.
    pub tints: [Vec4; 8],
    /// A team's colour round the jewel; `a` 1 where the seat has a team.
    pub teams: [Vec4; 8],
    /// The tear (DESIGN-v8, the owner's of 07.10.2026), on a piece of the
    /// tearing table (`table::pieces`): `y` the jagged line's seed, `z` the
    /// molten seam's brightness, `w` the piece's side (-1 mine, 1 far). The
    /// whole slab holds zero.
    pub rift: Vec4,
    /// Where the baked slow fields lie ([`FeltMaterial::warp`],
    /// `baylee_client_core::feltwarp::WarpField::rect`); zero until the grid
    /// for this cut has been computed, and the shader works them out itself.
    pub warp: Vec4,
    /// Where each hand pointed a moment ago in its sweep
    /// (`baylee_client_core::dial::Hand::trail`): the turn hand's in `xy`,
    /// the priority hand's in `zw` — its own direction when still, so a
    /// settled dial draws no trail and writes nothing.
    pub trail: Vec4,
    /// Shared table theme hook (`ActiveTableTheme` / `TableTheme::to_uniform`).
    /// `Vec4::ZERO` is Standard (zero visual change); `x == 1.0` is Advent;
    /// `x == 2.0` is Ranked (`z` carries the `rank_art` tier index `0..=11`),
    /// and `x == 3.0` is Adventure (`z` selects the local landscape).
    pub theme: Vec4,
    /// Radius of the passage, film opacity, RGB frame flag, quiet thirds.
    pub world: Vec4,
}

/// Adventure landscapes. The shell selects one from the seat ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landscape {
    /// Sonnenhain's lantern court.
    Town,
    /// The whispering forest.
    Forest,
    /// The subterranean Echo Vault.
    Vault,
}

/// Which visual theme the 3D table and sky wear for the currently open game.
///
/// Shared hook so seasonal (`Advent`) and competitive (`Ranked`) table
/// dressings compose cleanly while leaving `Standard` tables pixel-identical.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableTheme {
    /// Default unstyled tabletop for casual, Tower, and replay games.
    #[default]
    Standard,
    /// Arena of a private Adventure encounter.
    Adventure(Landscape),
    /// Seasonal Advent puzzle tabletop decoration.
    Advent {
        /// Advent calendar door number (`1..=24`).
        door: u8,
    },
    /// Competitive Ranked arena metallic trim and filigree decoration.
    Ranked {
        /// Official `rank_art` league palette index (`0..=11`).
        tier: u8,
    },
}

impl TableTheme {
    /// Encodes this theme into the 16-byte shader uniform shared by
    /// `felt.wesl` and `sky.wesl`.
    #[must_use]
    pub fn to_uniform(self) -> Vec4 {
        match self {
            Self::Standard => Vec4::ZERO,
            Self::Adventure(place) => Vec4::new(
                3.0,
                1.0,
                match place {
                    Landscape::Town => 0.0,
                    Landscape::Forest => 1.0,
                    Landscape::Vault => 2.0,
                },
                0.0,
            ),
            Self::Advent { door } => Vec4::new(1.0, 1.0, f32::from(door), 0.0),
            Self::Ranked { tier } => Vec4::new(2.0, 1.0, f32::from(tier), 0.0),
        }
    }

    /// Whether the festive Advent puzzle table Easter egg is active.
    #[must_use]
    pub const fn is_advent(self) -> bool {
        matches!(self, Self::Advent { .. })
    }
}

/// Active visual theme for the currently open 3D table.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveTableTheme(pub TableTheme);

/// Maps a ranked [`League`](baylee_account::ranked::League) to the `0..=11`
/// palette index shared with `rank_art::catalog::STYLES`.
#[must_use]
pub fn ranked_tier_index(league: baylee_account::ranked::League) -> u8 {
    use baylee_account::ranked::League;
    match league {
        League::Paper => 0,
        League::Wood => 1,
        League::Iron => 2,
        League::Bronze => 3,
        League::Silver => 4,
        League::Gold => 5,
        League::Platinum => 6,
        League::Diamond => 7,
        League::Master => 8,
        League::Grandmaster => 9,
        League::Champion => 10,
        League::Unranked => 11,
    }
}

/// Clears any game-mode table theme when returning to the lobby so Ranked or
/// Advent decorations never leak into subsequent casual or Tower games.
pub fn reset_table_theme(theme: Option<ResMut<ActiveTableTheme>>) {
    let Some(mut theme) = theme else {
        return;
    };
    if theme.0 != TableTheme::Standard {
        theme.0 = TableTheme::Standard;
    }
}

/// Random presentation seed, sampled once when a duel is created.
/// Kept on `Duel`, so resizing, reconnecting, and card updates retain the surface.
#[derive(Clone, Copy, Debug)]
pub struct TablePattern(
    /// Bounded shader domain parameters: offset, angle, and scale.
    pub Vec4,
);

impl TablePattern {
    /// Derives a deterministic table pattern from `seed`, mixing through
    /// `SplitMix64` so any table seed yields uniformly distributed offset,
    /// angle, and scale parameters.
    #[must_use]
    pub fn from_seed(seed: u64) -> Self {
        let mut z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let mixed = z ^ (z >> 31);
        let bytes = mixed.to_le_bytes();
        let part = |i| f32::from(u16::from_le_bytes([bytes[i], bytes[i + 1]])) / 256.0;
        Self(Vec4::new(part(0), part(2), part(4), part(6)))
    }
}

impl Default for TablePattern {
    fn default() -> Self {
        Self::from_seed(crate::host::fresh_seed())
    }
}

/// How bright the rail burns at the top of combat.
///
/// Above 1.0 deliberately, and what that buys is **saturation, not bloom**.
/// This comment used to say the camera was HDR and a value past white would
/// bloom; it is not and it does not. Since bevy 0.19 an HDR intermediate is
/// the opt-in `Hdr` *component*, the table camera carries no tone curve
/// (`Tonemapping::Linear`) and nothing else, and there is no bloom pass anywhere in this client — so
/// everything past 1.0 is clipped by the 8-bit target. The mistake is worth
/// recording rather than quietly deleting, because it is the mechanism the
/// next person designing light on this table will reach for: there is no
/// bloom to reach for, and a glow here has to be *painted* — an additive
/// term on the cloth, which is exactly what `felt.wesl` does with this
/// number.
///
/// What the overshoot does do is hold the middle of the rail at white while
/// the ends still fall off, which is what a lamp looks like. It is safe here
/// in a way it would not be anywhere else on this table: the cards use their
/// own unlit shader and take no light from the scene, so the glow spreads
/// over the felt and stops at the cardboard.
pub const WASH_GAIN: f32 = 1.80;

/// Which dressing a slab's pipeline is built for: the kind of [`TableTheme`],
/// as `felt.wesl` numbers them (`TABLE_THEME`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dressing(u32);

impl From<&FeltMaterial> for Dressing {
    fn from(material: &FeltMaterial) -> Self {
        if material.still.is_some() {
            Self(4)
        } else {
            Self(material.params.theme.x as u32)
        }
    }
}

/// The slab.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(Dressing)]
pub struct FeltMaterial {
    /// Everything the shader computes from. The cloth itself is arithmetic
    /// (see the module header); the textures below are numbers the
    /// arithmetic would otherwise redo on every pixel.
    #[uniform(0)]
    pub params: FeltParams,
    /// The points every part of every vein cell is near, worked out once per
    /// cut (`baylee_client_core::feltveins`, [`vein_points`]).
    #[texture(1, sample_type = "u_int")]
    pub veins: Handle<Image>,
    /// The cloth's slow fields — the warp, the heat, the silt — baked once
    /// per cut off the main thread ([`Bake`]); a one-texel stand-in until
    /// then, which the shader does not show ([`FeltParams::warp`]).
    #[texture(2)]
    #[sampler(3)]
    pub warp: Handle<Image>,
    /// How far every place is from the nearest channel, baked with them over
    /// the same rectangle and read through the same sampler.
    #[texture(4)]
    pub cut: Handle<Image>,
    /// The client's picture of noise, which grains the water, the molten
    /// rock and the rail ([`TileNoise`], kept by [`take_the_noise`]).
    #[texture(5)]
    #[sampler(6)]
    pub noise: Handle<Image>,
    /// The current plane's verified still.
    #[texture(7)]
    #[sampler(8)]
    pub still: Option<Handle<Image>>,
    /// The still we are walking away from.
    #[texture(9)]
    pub prior: Option<Handle<Image>>,
    /// Luma of the loop's current frame, as at the front door.
    #[texture(10)]
    pub film_y: Option<Handle<Image>>,
    /// Blue difference chroma of the current frame.
    #[texture(11)]
    pub film_u: Option<Handle<Image>>,
    /// Red difference chroma of the current frame.
    #[texture(12)]
    pub film_v: Option<Handle<Image>>,
}

/// Hands every slab, and every piece of one, the picture of noise: the grey
/// it is until it is painted, and then the painted one, which is another
/// handle. Runs after the slab is cut, in the same frame.
pub fn take_the_noise(
    noise: Res<TileNoise>,
    slabs: Query<&MeshMaterial3d<FeltMaterial>>,
    mut materials: ResMut<Assets<FeltMaterial>>,
) {
    for slab in &slabs {
        if materials
            .get(&slab.0)
            .is_some_and(|felt| felt.noise != noise.0)
            && let Some(mut felt) = materials.get_mut(&slab.0)
        {
            felt.noise = noise.0.clone();
        }
    }
}

/// Numbers as a texture the felt samples: half floats, filtered linearly,
/// clamped at the edges, `levels` from the finest copy to the coarsest.
/// `RENDER_WORLD` only, like the vein table.
fn grid<'a>(
    size: [u32; 2],
    format: TextureFormat,
    levels: impl IntoIterator<Item = &'a [f32]>,
) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    let (mut bytes, mut count) = (Vec::new(), 0);
    for level in levels {
        bytes.extend(
            level
                .iter()
                .flat_map(|value| half::f16::from_f32(*value).to_le_bytes()),
        );
        count += 1;
    }
    image.data = Some(bytes);
    image.texture_descriptor.mip_level_count = count;
    image.sampler = ImageSampler::linear();
    image
}

/// The baked slow fields as the felt samples them.
fn warp_image(field: &WarpField) -> Image {
    let size = [field.width, field.height];
    let texels = field.texels.as_flattened();
    grid(size, TextureFormat::Rgba16Float, [texels])
}

/// The baked distances from the channels as the felt samples them.
fn cut_image(field: &CutField) -> Image {
    let levels = field.levels.iter().map(Vec::as_slice);
    grid([field.width, field.height], TextureFormat::R16Float, levels)
}

/// The stand-ins a slab is cut with until its grids are baked, for
/// [`FeltMaterial::warp`] and [`FeltMaterial::cut`]: one texel each, of the
/// format the shader's binding expects, never shown.
#[must_use]
pub fn nothing_baked() -> [Image; 2] {
    [
        grid([1, 1], TextureFormat::Rgba16Float, [&[0.0; 4][..]]),
        grid([1, 1], TextureFormat::R16Float, [&[0.0][..]]),
    ]
}

/// What stands still on a slab, baked: the cloth's slow fields, the distance
/// from its channels, and the rectangle both cover ([`FeltParams::warp`]).
struct Baked {
    warp: Image,
    cut: Image,
    rect: Vec4,
}

/// The grids of a cut being baked beside the frames, on the slab they are
/// for. Until they are there the shader works them out for every pixel.
#[derive(Component)]
pub struct Bake(Beside<Baked>);

impl Bake {
    /// Starts baking for a slab `span` across under `pattern`, whose vein
    /// table is `veins`.
    #[must_use]
    pub fn start(span: Vec2, pattern: Vec4, veins: VeinTable) -> Self {
        let (span, pattern) = (span.to_array(), pattern.to_array());
        Self(Beside::start(|mut breath| async move {
            let mut warp = feltwarp::Bake::for_table(span, pattern);
            while warp.row() {
                breath.take().await;
            }
            let warp = warp.field();
            let mut cut = feltcut::Bake::over(&warp);
            while cut.row(pattern, &warp, &veins) {
                breath.take().await;
            }
            Baked {
                cut: cut_image(&cut.field()),
                rect: Vec4::from_array(warp.rect()),
                warp: warp_image(&warp),
            }
        }))
    }
}

/// Puts a finished bake on its slab's material: the shader reads the grids
/// from the next frame on. A slab cut again meanwhile has a new bake on it,
/// and the old one was dropped with its component, unfinished.
pub fn install_the_bake(
    mut commands: Commands,
    mut bakes: Query<(Entity, &mut Bake, &MeshMaterial3d<FeltMaterial>)>,
    mut materials: ResMut<Assets<FeltMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (entity, mut bake, material) in &mut bakes {
        let Some(baked) = bake.0.arrived() else {
            continue;
        };
        commands.entity(entity).remove::<Bake>();
        if let Some(mut material) = materials.get_mut(&material.0) {
            // The old textures go with their last handle, not before: a
            // tearing table's pieces may still be drawn with a copy of them.
            material.warp = images.add(baked.warp);
            material.cut = images.add(baked.cut);
            material.params.warp = baked.rect;
        }
    }
}

/// The vein table for a slab `span` across under `pattern`: the image the
/// felt reads its cell points from, the offsets that go in
/// [`FeltParams::veins`], and the table itself, for its [`Bake`].
///
/// `RENDER_WORLD` only: nothing on the CPU reads it again, so its bytes leave
/// the main world once uploaded. A duel's table is under half a megabyte.
#[must_use]
pub fn vein_points(span: Vec2, pattern: Vec4) -> (Image, Vec4, VeinTable) {
    let table = VeinTable::for_table(span.to_array(), pattern.to_array());
    let texels = table.texels.as_flattened();
    let image = Image::new(
        Extent3d {
            width: table.width,
            height: table.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        texels.iter().flat_map(|word| word.to_le_bytes()).collect(),
        TextureFormat::Rgba32Uint,
        RenderAssetUsages::RENDER_WORLD,
    );
    #[allow(clippy::cast_precision_loss)]
    let offsets = Vec4::new(
        table.offsets[0][0] as f32,
        table.offsets[0][1] as f32,
        table.offsets[1][0] as f32,
        table.offsets[1][1] as f32,
    );
    (image, offsets, table)
}

impl Material for FeltMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/felt.wesl".into()
    }

    /// The slab is the floor of the scene: opaque, and the only thing under
    /// the cards that is. Everything painted on top of it — the mats, the
    /// medallion, the glows — blends over it, which is what makes them read
    /// as lying on a table rather than as being the table.
    ///
    /// It is opaque *and* cut to shape, which is the point of the mesh being
    /// a racetrack: what shows outside the table is the sky, and it shows
    /// because there is no table there, not because the table is see-through.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Opaque
    }

    /// One pipeline a dressing. The theme is chosen before the table is cut
    /// and holds for the game, so a game builds one of them, under the
    /// table's cover.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = &mut descriptor.fragment {
            let Dressing(theme) = key.bind_group_data;
            fragment
                .shader_defs
                .push(ShaderDefVal::UInt("TABLE_THEME".into(), theme));
        }
        Ok(())
    }
}

/// The lamp a step calls for, packed for the shader.
#[must_use]
pub fn wash_of(step: baylee_view::Step) -> Vec4 {
    let light = tabletop::phase_light(step);
    Vec4::new(light.rgb[0], light.rgb[1], light.rgb[2], light.energy)
}

/// Installs the felt material and its shader.
pub struct FeltMaterialPlugin;

impl Plugin for FeltMaterialPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/felt.wesl");
        app.init_resource::<ActiveTableTheme>()
            .add_plugins(MaterialPlugin::<FeltMaterial>::default());
    }
}

#[cfg(test)]
mod pattern_tests {
    use super::*;

    /// The polynomial `colour.wesl` decodes a colour with is the sRGB curve
    /// to half of one of a screen's levels, and falls nowhere.
    #[test]
    fn the_shaders_colours_are_srgb() {
        let source = include_str!("shaders/colour.wesl");
        let factors = [1, 2, 3, 4, 5]
            .map(|at| crate::cardmat::testing::wgsl_const(source, &format!("LINEAR_{at}")));
        let mut last = 0.0;
        for step in 0..=1000u16 {
            let shown = f32::from(step) / 1000.0;
            let light = factors
                .iter()
                .rev()
                .fold(0.0, |sum, factor| (sum + factor) * shown);
            assert!(light >= last, "falls at {shown}");
            last = light;
            let back = Srgba::from(LinearRgba::rgb(light, light, light)).red;
            assert!(
                (back - shown).abs() * 255.0 < 0.5,
                "{shown} shows as {back}"
            );
        }
    }

    /// A slab is grained with the picture of noise there is, and with the
    /// painted one as soon as it takes the grey one's place.
    #[test]
    fn a_slab_takes_the_noise_there_is() {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .init_resource::<Assets<FeltMaterial>>()
            .add_systems(Update, take_the_noise);
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let [grey, painted] = nothing_baked().map(|image| images.add(image));
        let felt = FeltMaterial {
            params: FeltParams::default(),
            veins: Handle::default(),
            warp: Handle::default(),
            cut: Handle::default(),
            noise: Handle::default(),
            still: None,
            prior: None,
            film_y: None,
            film_u: None,
            film_v: None,
        };
        let mut felts = app.world_mut().resource_mut::<Assets<FeltMaterial>>();
        let felt = felts.add(felt);
        app.world_mut().spawn(MeshMaterial3d(felt.clone()));
        for noise in [grey, painted] {
            app.insert_resource(TileNoise(noise.clone()));
            app.update();
            let felts = app.world().resource::<Assets<FeltMaterial>>();
            assert_eq!(felts.get(&felt).map(|felt| &felt.noise), Some(&noise));
        }
    }

    #[test]
    fn distinct_seeds_produce_stable_bounded_shader_domains() {
        let a = TablePattern::from_seed(0).0;
        let b = TablePattern::from_seed(u64::MAX).0;
        assert_ne!(a, b);
        assert!(b.cmpge(Vec4::ZERO).all() && b.cmplt(Vec4::splat(256.0)).all());
        assert_eq!(a, TablePattern::from_seed(0).0);
        assert_eq!(b, TablePattern::from_seed(u64::MAX).0);
    }

    #[test]
    fn table_theme_uniform_encodes_standard_advent_and_ranked_distinctly() {
        assert_eq!(TableTheme::Standard.to_uniform(), Vec4::ZERO);
        assert_eq!(
            TableTheme::Advent { door: 12 }.to_uniform(),
            Vec4::new(1.0, 1.0, 12.0, 0.0)
        );
        assert_eq!(
            TableTheme::Ranked { tier: 7 }.to_uniform(),
            Vec4::new(2.0, 1.0, 7.0, 0.0)
        );
    }

    #[test]
    fn reset_table_theme_returns_ranked_and_advent_to_standard() {
        let mut app = App::new();
        app.insert_resource(ActiveTableTheme(TableTheme::Ranked { tier: 5 }))
            .add_systems(Update, reset_table_theme);
        app.update();
        assert_eq!(
            app.world().resource::<ActiveTableTheme>().0,
            TableTheme::Standard
        );

        app.world_mut().resource_mut::<ActiveTableTheme>().0 = TableTheme::Advent { door: 4 };
        app.update();
        assert_eq!(
            app.world().resource::<ActiveTableTheme>().0,
            TableTheme::Standard
        );
    }

    #[test]
    fn ranked_tier_index_maps_every_league_from_paper_to_champion() {
        use baylee_account::ranked::League;
        let expected = [
            (League::Paper, 0u8),
            (League::Wood, 1),
            (League::Iron, 2),
            (League::Bronze, 3),
            (League::Silver, 4),
            (League::Gold, 5),
            (League::Platinum, 6),
            (League::Diamond, 7),
            (League::Master, 8),
            (League::Grandmaster, 9),
            (League::Champion, 10),
            (League::Unranked, 11),
        ];
        for (league, idx) in expected {
            assert_eq!(ranked_tier_index(league), idx);
            let uniform = TableTheme::Ranked { tier: idx }.to_uniform();
            assert_eq!(uniform, Vec4::new(2.0, 1.0, f32::from(idx), 0.0));
        }
    }

    #[test]
    fn all_seats_and_replays_share_the_same_seeded_table_pattern() {
        use baylee_core::ids::PlayerId;
        use baylee_gamehost::replay::{Perspective, Verify, project};
        use std::ops::ControlFlow;

        let preset = crate::host::tests::duel_preset();
        let mut session = baylee_gamehost::Session::new_recorded(&preset, "test").expect("session");
        let s0 = session.game_static(PlayerId::new(0));
        let s1 = session.game_static(PlayerId::new(1));
        assert_ne!(s0.table_seed, 0);
        assert_eq!(s0.surface_seed(), s1.surface_seed());
        assert_eq!(
            TablePattern::from_seed(s0.surface_seed()).0,
            TablePattern::from_seed(s1.surface_seed()).0,
        );

        let record = session.take_record();
        let mut replay_seed = None;
        let _ = project(
            &record,
            vec!["P0".into(), "P1".into()],
            Perspective::Public,
            Verify::Stop,
            |moment| {
                for frame in &moment.frames {
                    if let Some(baylee_protocol::v1::envelope::Msg::GameStatic(msg)) = &frame.msg
                        && let Ok(st) =
                            baylee_core::wire::decode::<baylee_view::GameStatic>(&msg.statics)
                    {
                        replay_seed = Some(st.surface_seed());
                    }
                }
                ControlFlow::Break(())
            },
        );
        assert_eq!(replay_seed, Some(s0.surface_seed()));
    }

    #[test]
    fn table_theme_uniform_keeps_standard_zero_and_distinguishes_modes() {
        assert_eq!(TableTheme::Standard.to_uniform(), Vec4::ZERO);
        assert!(!TableTheme::Standard.is_advent());
        let advent = TableTheme::Advent { door: 24 };
        assert!(advent.is_advent());
        assert_eq!(advent.to_uniform(), Vec4::new(1.0, 1.0, 24.0, 0.0));
        let ranked = TableTheme::Ranked { tier: 7 };
        assert!(!ranked.is_advent());
        assert_eq!(ranked.to_uniform(), Vec4::new(2.0, 1.0, 7.0, 0.0));
        for (place, index) in [
            (Landscape::Town, 0.0),
            (Landscape::Forest, 1.0),
            (Landscape::Vault, 2.0),
        ] {
            assert_eq!(
                TableTheme::Adventure(place).to_uniform(),
                Vec4::new(3.0, 1.0, index, 0.0)
            );
        }
    }
}

#[cfg(test)]
mod warp_tests {
    use super::*;

    /// A bake started on a slab ends on its material: the grid's texture in
    /// place of the stand-in, and the rect that tells the shader to read it
    /// — the same rect the grid itself names. Until then the material says
    /// zero, and the shader computes.
    #[test]
    fn a_finished_bake_is_put_on_its_slab() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<FeltMaterial>>()
            .add_systems(Update, install_the_bake);
        let (span, pattern) = (Vec2::new(6.0, 4.0), Vec4::new(3.0, 5.0, 64.0, 128.0));
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let [stand_in, no_cut] = nothing_baked().map(|image| images.add(image));
        let material = app
            .world_mut()
            .resource_mut::<Assets<FeltMaterial>>()
            .add(FeltMaterial {
                params: FeltParams::default(),
                veins: Handle::default(),
                warp: stand_in.clone(),
                cut: no_cut.clone(),
                noise: Handle::default(),
                still: None,
                prior: None,
                film_y: None,
                film_u: None,
                film_v: None,
            });
        let (_, _, veins) = vein_points(span, pattern);
        let slab = app
            .world_mut()
            .spawn((
                MeshMaterial3d(material.clone()),
                Bake::start(span, pattern, veins),
            ))
            .id();
        for _ in 0..20_000 {
            app.update();
            if app.world().get::<Bake>(slab).is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(app.world().get::<Bake>(slab).is_none(), "the bake finished");
        let materials = app.world().resource::<Assets<FeltMaterial>>();
        let felt = materials.get(&material).expect("the material");
        let field = WarpField::for_table(span.to_array(), pattern.to_array());
        assert_eq!(felt.params.warp, Vec4::from_array(field.rect()));
        assert_ne!(felt.warp, stand_in, "the stand-in was replaced");
        assert_ne!(felt.cut, no_cut, "and so was the other");
        let images = app.world().resource::<Assets<Image>>();
        let image = images.get(&felt.warp).expect("the grid's texture");
        assert_eq!((image.width(), image.height()), (field.width, field.height));
        let image = images.get(&felt.cut).expect("the distances");
        // Down to one texel, and a byte count that says so.
        let levels = image.texture_descriptor.mip_level_count;
        assert_eq!(levels, image.width().max(image.height()).ilog2() + 1);
        let texels: u32 = (0..levels)
            .map(|level| (image.width() >> level).max(1) * (image.height() >> level).max(1))
            .sum();
        assert_eq!(image.data.as_ref().map(Vec::len), Some(texels as usize * 2));
    }

    /// The texture holds the grid's numbers as half floats, texel for texel.
    #[test]
    fn the_texture_holds_the_grid() {
        let field = WarpField::for_table([3.0, 2.0], [0.0, 0.0, 0.0, 0.0]);
        let image = warp_image(&field);
        let bytes = image.data.as_ref().expect("bytes");
        assert_eq!(bytes.len(), field.texels.len() * 8);
        for (i, texel) in field.texels.iter().enumerate().step_by(7) {
            for (c, value) in texel.iter().enumerate() {
                let at = (i * 4 + c) * 2;
                let read = half::f16::from_le_bytes([bytes[at], bytes[at + 1]]).to_f32();
                assert!((read - value).abs() < 1e-3, "texel {i} channel {c}");
            }
        }
    }
}
