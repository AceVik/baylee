//! Season-independent rank paints and open-centred portrait frames.
//! Each distinct design shares one material across every visible profile and board row.
use bevy::{
    asset::embedded_asset,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use std::collections::HashMap;

mod catalog;
mod promotion;
pub mod table;
pub use catalog::embed as embed_art;
pub use promotion::Promotion;

/// `PostUpdate` set that attaches `MaterialNode` to newly spawned `RankArt`
/// entities. Systems that spawn `RankArt` in `PostUpdate` (such as
/// `arrival::lineup::sync`) order `.before(Dress)` so badges render on frame 1
/// without a single-frame blank pop-in.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Dress;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Surface {
    Helmet,
    Cards,
    Frame,
    DeckFrame,
}

/// The rank medal, helmet or frame a node shows: a league tier, a division, a podium place and the surface it is drawn on.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RankArt {
    tier: u8,
    division: u8,
    podium: u8,
    surface: Surface,
}

impl RankArt {
    /// The art for `league` (by English name or slug) with its division and, in the top league, a podium place for a non-deck badge, or `None` for an unknown league. A deck badge is drawn on cards, any other on a helmet.
    pub fn badge(
        league: &str,
        division: Option<u8>,
        deck: bool,
        place: Option<u32>,
    ) -> Option<Self> {
        let tier = catalog::STYLES.iter().position(|style| {
            style.english.eq_ignore_ascii_case(league) || style.slug.eq_ignore_ascii_case(league)
        })?;
        let divisions = catalog::STYLES[tier].divisions;
        Some(Self {
            tier: tier as u8,
            division: division
                .filter(|n| (1..=divisions).contains(n))
                .unwrap_or(0),
            podium: match place {
                Some(n @ 1..=3) if tier == 10 && !deck => n as u8,
                _ => 0,
            },
            surface: if deck {
                Surface::Cards
            } else {
                Surface::Helmet
            },
        })
    }

    /// The frame art for `league`, `division` and `place`, or `None` for an unknown league.
    pub fn frame(league: &str, division: Option<u8>, place: Option<u32>) -> Option<Self> {
        let mut art = Self::badge(league, division, false, place)?;
        art.surface = Surface::Frame;
        Some(art)
    }

    /// The frame art for a deck of `league`, `division` and `place`, or `None` for an unknown league.
    pub fn deck_frame(league: &str, division: Option<u8>, place: Option<u32>) -> Option<Self> {
        let mut art = Self::frame(league, division, place)?;
        art.surface = Surface::DeckFrame;
        Some(art)
    }

    /// Diameter of the mounted portrait as a fraction of the engraved master.
    pub fn portrait_scale(self) -> f32 {
        match self.tier {
            0..=1 => 0.81,
            2..=4 => 0.77,
            5..=7 => 0.73,
            8..=10 => 0.67,
            _ => 0.95,
        }
    }

    fn path(self) -> String {
        let style = catalog::STYLES[usize::from(self.tier)];
        let track = if matches!(self.surface, Surface::Cards | Surface::DeckFrame) {
            "deck"
        } else {
            "player"
        };
        let suffix = if self.podium > 0 {
            ["", "-1", "-2", "-3"][usize::from(self.podium)]
        } else {
            ["", "-i", "-ii", "-iii", "-iv"][usize::from(self.division)]
        };
        let folder = if matches!(self.surface, Surface::Frame | Surface::DeckFrame) {
            "frames/"
        } else {
            ""
        };
        let source = if cfg!(target_arch = "wasm32") {
            ""
        } else {
            "embedded://baylee_client_table/"
        };
        format!("{source}ranks/{folder}{track}/{}{suffix}.png", style.slug)
    }

    fn step(self) -> u8 {
        if self.division == 0 {
            0
        } else {
            catalog::STYLES[usize::from(self.tier)].divisions + 1 - self.division
        }
    }

    /// Official sRGB metallic accent for tier `0..=11` (`catalog::STYLES`).
    #[must_use]
    pub fn tier_metal(tier: u8) -> Color {
        let style = catalog::STYLES
            .get(usize::from(tier))
            .unwrap_or(&catalog::STYLES[usize::from(catalog::UNRANKED)]);
        Color::srgb_u8(style.metal[0], style.metal[1], style.metal[2])
    }

    /// Official sRGB jewel accent for tier `0..=11` (`catalog::STYLES`).
    #[must_use]
    pub fn tier_gem(tier: u8) -> Color {
        let style = catalog::STYLES
            .get(usize::from(tier))
            .unwrap_or(&catalog::STYLES[usize::from(catalog::UNRANKED)]);
        Color::srgb_u8(style.gem[0], style.gem[1], style.gem[2])
    }

    fn colours(self) -> ([u8; 3], [u8; 3]) {
        let style = catalog::STYLES[usize::from(self.tier)];
        match self.podium {
            3 => ([218, 155, 116], [249, 166, 171]),
            2 => ([219, 229, 240], [132, 201, 255]),
            _ => (style.metal, style.gem),
        }
    }

    /// Only confirmed ranks have a painting and earn the engraved metal.
    #[must_use]
    pub fn is_placed(self) -> bool {
        self.tier < catalog::UNRANKED
    }

    /// Metal for small text on the dark seat plates, including podium alloys.
    #[must_use]
    pub fn label_ink(self) -> Color {
        let [r, g, b] = self.colours().0;
        let metal = Color::srgb_u8(r, g, b);
        match self.tier {
            1 => metal.mix(&crate::hud::palette::INK, 0.42),
            2 | 3 => metal.mix(&crate::hud::palette::INK, 0.24),
            _ => metal,
        }
    }

    /// This exact rank's metal, a podium's alloy included.
    #[must_use]
    pub fn metal(self) -> Color {
        let [r, g, b] = self.colours().0;
        Color::srgb_u8(r, g, b)
    }

    /// Jewel colour of this exact rank, including the three Champion finishes.
    #[must_use]
    pub fn gem(self) -> Color {
        let [r, g, b] = self.colours().1;
        Color::srgb_u8(r, g, b)
    }

    /// Preloads the embedded PNG backing this rank emblem/frame into Bevy's
    /// asset server ahead of reveal so it renders on frame 1 with zero pop-in.
    pub fn warm(self, server: &AssetServer) -> Option<Handle<Image>> {
        self.is_placed().then(|| server.load(self.path()))
    }
}

#[derive(Clone, Copy, ShaderType)]
struct Params {
    // Tier, earned division step, podium, surface (helmet, fan, portrait frame).
    kind: UVec4,
    // Loop period in seconds; stationary when period or motion is zero.
    timing: Vec4,
    metal: Vec4,
    gem: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Material {
    #[uniform(0)]
    params: Params,
    #[texture(1)]
    #[sampler(2)]
    image: Option<Handle<Image>>,
}

impl UiMaterial for Material {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/rank_art/surface.wesl".into()
    }
}

/// Relative bleed margin around a borderless rank emblem for its animated
/// shadow-glow quad (fraction of emblem width/height on each side).
pub const GLOW_PAD_RATIO: f32 = 0.28;

/// Borderless animated shadow-glow underlay for a seasonal [`RankArt`] emblem.
/// Dressed in the same [`Dress`] set as [`RankArt`] so frame 1 renders complete
/// with zero pop-in and zero uniform uploads at rest.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RankGlow(pub RankArt);

#[derive(Clone, Copy, ShaderType)]
struct GlowParams {
    // Linear RGB tier metal colour; alpha carries glow intensity.
    metal: Vec4,
    // Linear RGB tier gem colour; alpha = 1.0 when texture bound, else 0.0.
    gem: Vec4,
    // Loop period (s), motion (0/1), UV inverse scale, normalized tier (0..1).
    timing: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct GlowMaterial {
    #[uniform(0)]
    params: GlowParams,
    #[texture(1)]
    #[sampler(2)]
    image: Option<Handle<Image>>,
}

impl UiMaterial for GlowMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/rank_glow.wesl".into()
    }
}

#[derive(Resource, Default)]
struct Paints {
    handles: HashMap<RankArt, Handle<Material>>,
    glow_handles: HashMap<RankArt, Handle<GlowMaterial>>,
    // Shader libraries must outlive drawing entities, including while the lobby is closed.
    _library: Handle<Shader>,
    still: Option<bool>,
}

fn linear(rgb: [u8; 3]) -> Vec4 {
    let c = Color::srgb_u8(rgb[0], rgb[1], rgb[2]).to_linear();
    Vec4::new(c.red, c.green, c.blue, 1.0)
}

fn paint(art: RankArt, server: &AssetServer, motion: f32) -> Material {
    let s = catalog::STYLES[usize::from(art.tier)];
    let (metal, gem) = art.colours();
    Material {
        params: Params {
            kind: UVec4::new(
                u32::from(art.tier),
                u32::from(art.step()),
                u32::from(art.podium),
                art.surface as u32,
            ),
            timing: Vec4::new(f32::from(s.period), motion, 0.0, 0.0),
            metal: linear(metal),
            gem: linear(gem),
        },
        image: (art.tier != catalog::UNRANKED).then(|| server.load(art.path())),
    }
}

fn glow_intensity(tier: u8) -> f32 {
    match tier {
        0 => 0.70,
        1 => 0.76,
        2 => 0.82,
        3 => 0.88,
        4 => 0.94,
        5 => 1.00,
        6 => 1.06,
        7 => 1.12,
        8 => 1.16,
        9 => 1.20,
        10 => 1.24,
        _ => 0.54,
    }
}

fn paint_glow(art: RankArt, server: &AssetServer, motion: f32) -> GlowMaterial {
    let s = catalog::STYLES[usize::from(art.tier)];
    let (metal, gem) = art.colours();
    let has_tex = art.tier != catalog::UNRANKED;
    let period = if s.period > 0 {
        f32::from(s.period)
    } else {
        11.0
    };
    let tier_norm = if has_tex {
        f32::from(art.tier.min(10)) / 10.0
    } else {
        0.0
    };
    let mut metal_lin = linear(metal);
    metal_lin.w = glow_intensity(art.tier);
    let mut gem_lin = linear(gem);
    gem_lin.w = if has_tex { 1.0 } else { 0.0 };
    GlowMaterial {
        params: GlowParams {
            metal: metal_lin,
            gem: gem_lin,
            timing: Vec4::new(period, motion, 1.0 + 2.0 * GLOW_PAD_RATIO, tier_norm),
        },
        image: has_tex.then(|| server.load(art.path())),
    }
}

#[allow(clippy::too_many_arguments)]
fn dress(
    mut commands: Commands,
    changed: Query<(Entity, &RankArt), Changed<RankArt>>,
    changed_glow: Query<(Entity, &RankGlow), Changed<RankGlow>>,
    mut paints: ResMut<Paints>,
    mut materials: ResMut<Assets<Material>>,
    mut glow_materials: Option<ResMut<Assets<GlowMaterial>>>,
    server: Res<AssetServer>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
) {
    let still = crate::quality::ambient_still(
        prefs.as_ref().is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    let motion = if still { 0.0 } else { 1.0 };
    if paints.still != Some(still) {
        for handle in paints.handles.values() {
            if let Some(mut material) = materials.get_mut(handle) {
                material.params.timing.y = motion;
            }
        }
        if let Some(glows) = glow_materials.as_deref_mut() {
            for handle in paints.glow_handles.values() {
                if let Some(mut material) = glows.get_mut(handle) {
                    material.params.timing.y = motion;
                }
            }
        }
        paints.still = Some(still);
    }
    for (entity, &art) in &changed {
        let handle = paints
            .handles
            .entry(art)
            .or_insert_with(|| materials.add(paint(art, &server, motion)))
            .clone();
        commands.entity(entity).try_insert(MaterialNode(handle));
    }
    if let Some(glows) = glow_materials.as_deref_mut() {
        for (entity, &RankGlow(art)) in &changed_glow {
            let handle = paints
                .glow_handles
                .entry(art)
                .or_insert_with(|| glows.add(paint_glow(art, &server, motion)))
                .clone();
            commands.entity(entity).try_insert(MaterialNode(handle));
        }
    }
}

/// The gallery has its own entry points. In the client this is only an import.
pub(crate) const FINISH: &str = "embedded://baylee_client_table/rank_art/finish.wesl";

/// Registers the promotion message and the rank art material and its systems. It does nothing without an asset server and a render app.
pub fn install(app: &mut App) {
    app.add_message::<Promotion>();
    if !app.world().contains_resource::<AssetServer>()
        || app.get_sub_app(bevy::render::RenderApp).is_none()
    {
        return;
    }
    embed_art(app.world().resource());
    let library = app.world().resource::<AssetServer>().load(FINISH);
    embedded_asset!(app, "rank_art/surface.wesl");
    embedded_asset!(app, "shaders/rank_glow.wesl");
    bevy::shader::load_shader_library!(app, "rank_art/portrait.wesl");
    app.insert_resource(Paints {
        _library: library,
        ..default()
    })
    .add_plugins((
        UiMaterialPlugin::<Material>::default(),
        UiMaterialPlugin::<GlowMaterial>::default(),
    ))
    .add_systems(
        PostUpdate,
        (dress, ApplyDeferred)
            .chain()
            .in_set(Dress)
            .before(bevy::ui::UiSystems::Prepare)
            .before(bevy::ui::UiSystems::Content)
            .before(bevy::ui::UiSystems::Layout)
            .before(bevy::ui::UiSystems::Stack)
            .before(bevy::asset::AssetEventSystems),
    );
    promotion::install(app);
}

#[cfg(test)]
mod tests;
