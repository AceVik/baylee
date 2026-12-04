//! Shader-driven visual aura and league-adaptive metallic themes for Ranked
//! matchmaking search, queue CTA, match-found celebration, disabled/recover
//! calm frames, and leaderboard podium highlights (`shaders/ranked_aura.wesl`).
//!
//! Headless tests have no asset server/render world: [`install`] registers the
//! UI material only when an [`AssetServer`] is present, and [`dress`] is a
//! no-op without one.
use crate::ambience::{ClickPulse, Feel};
use crate::shellkit::{px_fixed, tokens};
use baylee_account::ranked::League;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// Visual scenario mode rendered by `shaders/ranked_aura.wesl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AuraMode {
    /// Active matchmaking search: rising arcane/ember sparks + scanning light ribbon.
    Search,
    /// Match found celebration: converging golden/league halo burst.
    Found,
    /// Leaderboard podium (top 3) or self-row metallic shimmer.
    Podium,
    /// League-adaptive Queue CTA ("Gegner suchen"): an enamel plaque in its
    /// frame, lit by the league's hearth. The pointer (`boost`) fills the
    /// frame's channel with light and sends two glints round it, a press
    /// pushes its head in, a click sends one ring out.
    QueueCta,
    /// The same plaque asleep, for Disabled or Recover states: its shade and
    /// a trace of its light, nothing that moves.
    Disabled,
}

impl AuraMode {
    pub(crate) const fn as_f32(self) -> f32 {
        match self {
            Self::Search => 0.0,
            Self::Found => 1.0,
            Self::Podium => 2.0,
            Self::QueueCta => 3.0,
            Self::Disabled => 4.0,
        }
    }
}

/// Complete league-adaptive visual palette for the Ranked queue CTA, crest
/// medallion, corner accents, hover surge, click pulse, and `ranked_aura.wesl`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LeagueTheme {
    /// Deep resting surface colour of the CTA button.
    pub(crate) bg: Color,
    /// Warmed/lifted surface tint on pointer hover.
    pub(crate) bg_hot: Color,
    /// Primary metallic frame, filigree brackets, and medallion rim.
    pub(crate) metal: Color,
    /// Luminous jewel / highlight colour (gem accents, icons, sheen peak).
    pub(crate) gem: Color,
    /// Resting outer border colour.
    pub(crate) border_rest: Color,
    /// Luminous border colour on hover.
    pub(crate) border_hot: Color,
    /// Pressed outer border colour.
    pub(crate) border_press: Color,
    /// Primary shader glow colour (`accent` uniform).
    pub(crate) aura_accent: Color,
    /// Secondary shader highlight/spark colour (`secondary` uniform).
    pub(crate) aura_secondary: Color,
    /// Primary title text ink on the CTA button.
    pub(crate) ink: Color,
    /// Sub-caption text ink (format name).
    pub(crate) sub_ink: Color,
    /// Stationary click-pulse flash surface colour.
    pub(crate) pulse_bg: Color,
    /// Stationary click-pulse flash border colour.
    pub(crate) pulse_border: Color,
    /// Stationary click-pulse radial halo colour.
    pub(crate) pulse_halo: Color,
    /// Base shader intensity for this tier (scales gracefully with prestige).
    pub(crate) cta_intensity: f32,
}

impl LeagueTheme {
    /// Returns the tailored metallic + jewel theme for any Ranked league,
    /// aligned with the painted rank crests (`rank_art/catalog.rs`), plus a
    /// clean iron/slate treatment for [`League::Unranked`].
    const UNRANKED: Self = Self {
        bg: Color::srgb(0.09, 0.11, 0.15),
        bg_hot: Color::srgb(0.14, 0.17, 0.23),
        metal: Color::srgb(0.52, 0.59, 0.65),
        gem: Color::srgb(0.73, 0.80, 0.86),
        border_rest: Color::srgb(0.45, 0.52, 0.58),
        border_hot: Color::srgb(0.76, 0.84, 0.90),
        border_press: Color::srgb(0.36, 0.42, 0.48),
        aura_accent: Color::srgb(0.40, 0.50, 0.60),
        aura_secondary: Color::srgb(0.75, 0.83, 0.89),
        ink: Color::srgb(0.93, 0.96, 0.98),
        sub_ink: Color::srgb(0.70, 0.78, 0.84),
        pulse_bg: Color::srgb(0.22, 0.28, 0.35),
        pulse_border: Color::srgb(0.84, 0.91, 0.96),
        pulse_halo: Color::srgba(0.56, 0.67, 0.77, 0.42),
        cta_intensity: 0.92,
    };

    const PAPER: Self = Self {
        bg: Color::srgb(0.13, 0.11, 0.09),
        bg_hot: Color::srgb(0.20, 0.17, 0.13),
        metal: Color::srgb(0.72, 0.64, 0.49),
        gem: Color::srgb(0.93, 0.86, 0.68),
        border_rest: Color::srgb(0.65, 0.57, 0.44),
        border_hot: Color::srgb(0.95, 0.88, 0.71),
        border_press: Color::srgb(0.52, 0.45, 0.34),
        aura_accent: Color::srgb(0.68, 0.58, 0.42),
        aura_secondary: Color::srgb(0.95, 0.88, 0.72),
        ink: Color::srgb(0.98, 0.95, 0.88),
        sub_ink: Color::srgb(0.86, 0.78, 0.61),
        pulse_bg: Color::srgb(0.34, 0.29, 0.21),
        pulse_border: Color::srgb(0.97, 0.92, 0.78),
        pulse_halo: Color::srgba(0.86, 0.77, 0.58, 0.44),
        cta_intensity: 0.96,
    };

    const WOOD: Self = Self {
        bg: Color::srgb(0.13, 0.09, 0.06),
        bg_hot: Color::srgb(0.21, 0.14, 0.09),
        metal: Color::srgb(0.64, 0.40, 0.23),
        gem: Color::srgb(0.88, 0.62, 0.34),
        border_rest: Color::srgb(0.58, 0.36, 0.20),
        border_hot: Color::srgb(0.92, 0.68, 0.38),
        border_press: Color::srgb(0.46, 0.28, 0.15),
        aura_accent: Color::srgb(0.66, 0.38, 0.18),
        aura_secondary: Color::srgb(0.92, 0.66, 0.36),
        ink: Color::srgb(0.98, 0.93, 0.86),
        sub_ink: Color::srgb(0.86, 0.66, 0.44),
        pulse_bg: Color::srgb(0.35, 0.22, 0.12),
        pulse_border: Color::srgb(0.95, 0.76, 0.50),
        pulse_halo: Color::srgba(0.84, 0.56, 0.28, 0.46),
        cta_intensity: 0.98,
    };

    const IRON: Self = Self {
        bg: Color::srgb(0.08, 0.10, 0.13),
        bg_hot: Color::srgb(0.14, 0.18, 0.23),
        metal: Color::srgb(0.53, 0.60, 0.67),
        gem: Color::srgb(0.76, 0.85, 0.92),
        border_rest: Color::srgb(0.48, 0.55, 0.62),
        border_hot: Color::srgb(0.82, 0.90, 0.96),
        border_press: Color::srgb(0.36, 0.42, 0.49),
        aura_accent: Color::srgb(0.44, 0.54, 0.64),
        aura_secondary: Color::srgb(0.80, 0.89, 0.96),
        ink: Color::srgb(0.95, 0.97, 1.00),
        sub_ink: Color::srgb(0.73, 0.82, 0.90),
        pulse_bg: Color::srgb(0.24, 0.31, 0.39),
        pulse_border: Color::srgb(0.88, 0.94, 0.99),
        pulse_halo: Color::srgba(0.62, 0.74, 0.86, 0.46),
        cta_intensity: 1.00,
    };

    const BRONZE: Self = Self {
        bg: Color::srgb(0.13, 0.09, 0.07),
        bg_hot: Color::srgb(0.20, 0.14, 0.11),
        metal: Color::srgb(0.78, 0.49, 0.29),
        gem: Color::srgb(0.42, 0.76, 0.67),
        border_rest: Color::srgb(0.73, 0.45, 0.26),
        border_hot: Color::srgb(0.93, 0.64, 0.40),
        border_press: Color::srgb(0.56, 0.34, 0.19),
        aura_accent: Color::srgb(0.78, 0.46, 0.24),
        aura_secondary: Color::srgb(0.44, 0.80, 0.70),
        ink: Color::srgb(0.99, 0.94, 0.88),
        sub_ink: Color::srgb(0.60, 0.86, 0.78),
        pulse_bg: Color::srgb(0.38, 0.24, 0.15),
        pulse_border: Color::srgb(0.68, 0.94, 0.86),
        pulse_halo: Color::srgba(0.84, 0.54, 0.30, 0.48),
        cta_intensity: 1.04,
    };

    const SILVER: Self = Self {
        bg: Color::srgb(0.08, 0.11, 0.16),
        bg_hot: Color::srgb(0.13, 0.19, 0.27),
        metal: Color::srgb(0.76, 0.83, 0.91),
        gem: Color::srgb(0.60, 0.84, 0.98),
        border_rest: Color::srgb(0.68, 0.77, 0.86),
        border_hot: Color::srgb(0.88, 0.95, 1.00),
        border_press: Color::srgb(0.50, 0.59, 0.69),
        aura_accent: Color::srgb(0.56, 0.72, 0.88),
        aura_secondary: Color::srgb(0.84, 0.94, 1.00),
        ink: Color::srgb(0.96, 0.98, 1.00),
        sub_ink: Color::srgb(0.74, 0.88, 0.98),
        pulse_bg: Color::srgb(0.24, 0.36, 0.48),
        pulse_border: Color::srgb(0.90, 0.96, 1.00),
        pulse_halo: Color::srgba(0.68, 0.84, 0.98, 0.50),
        cta_intensity: 1.06,
    };

    const GOLD: Self = Self {
        bg: Color::srgb(0.11, 0.09, 0.06),
        bg_hot: Color::srgb(0.21, 0.15, 0.08),
        metal: Color::srgb(0.94, 0.74, 0.28),
        gem: Color::srgb(1.00, 0.89, 0.52),
        border_rest: Color::srgb(0.86, 0.66, 0.24),
        border_hot: Color::srgb(1.00, 0.89, 0.52),
        border_press: Color::srgb(0.68, 0.50, 0.18),
        aura_accent: Color::srgb(0.86, 0.46, 0.15),
        aura_secondary: Color::srgb(1.00, 0.87, 0.46),
        ink: Color::srgb(0.99, 0.96, 0.89),
        sub_ink: Color::srgb(0.95, 0.82, 0.48),
        pulse_bg: Color::srgb(0.45, 0.32, 0.13),
        pulse_border: Color::srgb(1.00, 0.93, 0.66),
        pulse_halo: Color::srgba(0.96, 0.76, 0.30, 0.54),
        cta_intensity: 1.10,
    };

    const PLATINUM: Self = Self {
        bg: Color::srgb(0.06, 0.12, 0.13),
        bg_hot: Color::srgb(0.10, 0.20, 0.22),
        metal: Color::srgb(0.75, 0.90, 0.89),
        gem: Color::srgb(0.38, 0.92, 0.82),
        border_rest: Color::srgb(0.48, 0.82, 0.78),
        border_hot: Color::srgb(0.76, 0.98, 0.94),
        border_press: Color::srgb(0.32, 0.62, 0.58),
        aura_accent: Color::srgb(0.24, 0.76, 0.70),
        aura_secondary: Color::srgb(0.76, 0.98, 0.94),
        ink: Color::srgb(0.94, 1.00, 0.99),
        sub_ink: Color::srgb(0.62, 0.94, 0.88),
        pulse_bg: Color::srgb(0.16, 0.42, 0.40),
        pulse_border: Color::srgb(0.80, 1.00, 0.96),
        pulse_halo: Color::srgba(0.38, 0.90, 0.82, 0.54),
        cta_intensity: 1.12,
    };

    const DIAMOND: Self = Self {
        bg: Color::srgb(0.06, 0.10, 0.18),
        bg_hot: Color::srgb(0.10, 0.17, 0.30),
        metal: Color::srgb(0.62, 0.84, 0.98),
        gem: Color::srgb(0.34, 0.76, 1.00),
        border_rest: Color::srgb(0.42, 0.72, 0.96),
        border_hot: Color::srgb(0.78, 0.93, 1.00),
        border_press: Color::srgb(0.28, 0.54, 0.80),
        aura_accent: Color::srgb(0.22, 0.58, 0.98),
        aura_secondary: Color::srgb(0.78, 0.94, 1.00),
        ink: Color::srgb(0.95, 0.98, 1.00),
        sub_ink: Color::srgb(0.68, 0.88, 1.00),
        pulse_bg: Color::srgb(0.16, 0.36, 0.58),
        pulse_border: Color::srgb(0.82, 0.95, 1.00),
        pulse_halo: Color::srgba(0.36, 0.76, 1.00, 0.56),
        cta_intensity: 1.15,
    };

    const MASTER: Self = Self {
        bg: Color::srgb(0.11, 0.07, 0.16),
        bg_hot: Color::srgb(0.19, 0.11, 0.27),
        metal: Color::srgb(0.86, 0.68, 0.40),
        gem: Color::srgb(0.74, 0.48, 0.99),
        border_rest: Color::srgb(0.74, 0.48, 0.94),
        border_hot: Color::srgb(0.95, 0.82, 0.56),
        border_press: Color::srgb(0.56, 0.34, 0.74),
        aura_accent: Color::srgb(0.64, 0.32, 0.94),
        aura_secondary: Color::srgb(0.96, 0.78, 0.46),
        ink: Color::srgb(0.98, 0.95, 1.00),
        sub_ink: Color::srgb(0.86, 0.72, 1.00),
        pulse_bg: Color::srgb(0.34, 0.20, 0.48),
        pulse_border: Color::srgb(0.96, 0.86, 1.00),
        pulse_halo: Color::srgba(0.74, 0.46, 0.98, 0.58),
        cta_intensity: 1.18,
    };

    const GRANDMASTER: Self = Self {
        bg: Color::srgb(0.14, 0.06, 0.09),
        bg_hot: Color::srgb(0.24, 0.09, 0.14),
        metal: Color::srgb(0.90, 0.64, 0.52),
        gem: Color::srgb(0.98, 0.32, 0.42),
        border_rest: Color::srgb(0.88, 0.34, 0.42),
        border_hot: Color::srgb(1.00, 0.74, 0.62),
        border_press: Color::srgb(0.66, 0.22, 0.29),
        aura_accent: Color::srgb(0.90, 0.22, 0.34),
        aura_secondary: Color::srgb(1.00, 0.72, 0.58),
        ink: Color::srgb(1.00, 0.94, 0.95),
        sub_ink: Color::srgb(0.98, 0.68, 0.68),
        pulse_bg: Color::srgb(0.46, 0.14, 0.22),
        pulse_border: Color::srgb(1.00, 0.80, 0.74),
        pulse_halo: Color::srgba(0.96, 0.32, 0.42, 0.60),
        cta_intensity: 1.20,
    };

    const CHAMPION: Self = Self {
        bg: Color::srgb(0.11, 0.09, 0.13),
        bg_hot: Color::srgb(0.20, 0.16, 0.12),
        metal: Color::srgb(0.97, 0.82, 0.48),
        gem: Color::srgb(0.88, 0.95, 1.00),
        border_rest: Color::srgb(0.95, 0.79, 0.42),
        border_hot: Color::srgb(0.96, 0.98, 1.00),
        border_press: Color::srgb(0.75, 0.60, 0.30),
        aura_accent: Color::srgb(0.96, 0.74, 0.28),
        aura_secondary: Color::srgb(0.90, 0.96, 1.00),
        ink: Color::srgb(1.00, 0.98, 0.92),
        sub_ink: Color::srgb(0.94, 0.90, 0.74),
        pulse_bg: Color::srgb(0.46, 0.36, 0.18),
        pulse_border: Color::srgb(0.96, 0.98, 1.00),
        pulse_halo: Color::srgba(0.98, 0.84, 0.48, 0.62),
        cta_intensity: 1.24,
    };

    #[must_use]
    pub(crate) const fn for_league(league: League) -> Self {
        match league {
            League::Unranked => Self::UNRANKED,
            League::Paper => Self::PAPER,
            League::Wood => Self::WOOD,
            League::Iron => Self::IRON,
            League::Bronze => Self::BRONZE,
            League::Silver => Self::SILVER,
            League::Gold => Self::GOLD,
            League::Platinum => Self::PLATINUM,
            League::Diamond => Self::DIAMOND,
            League::Master => Self::MASTER,
            League::Grandmaster => Self::GRANDMASTER,
            League::Champion => Self::CHAMPION,
        }
    }

    /// Stationary click pulse tuned to this league's metallic palette.
    #[must_use]
    pub(crate) const fn click_pulse(self) -> ClickPulse {
        ClickPulse {
            flash_bg: self.pulse_bg,
            flash_border: self.pulse_border,
            halo: self.pulse_halo,
            keep_elevation: true,
            energy: 0.0,
            was_pressed: false,
        }
    }
}

/// Marker placed on a Ranked UI panel/row/button that wears an animated aura overlay.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct RankedAura {
    pub(crate) mode: AuraMode,
    pub(crate) accent: Color,
    pub(crate) secondary: Color,
    pub(crate) intensity: f32,
}

impl RankedAura {
    /// Active matchmaking search aura adapted to the player's current league.
    pub(super) const fn search(league: League) -> Self {
        let theme = LeagueTheme::for_league(league);
        Self {
            mode: AuraMode::Search,
            accent: theme.aura_accent,
            secondary: theme.aura_secondary,
            intensity: 1.05,
        }
    }

    /// Match found celebration aura: converging golden + league halo burst.
    pub(super) const fn found(league: League) -> Self {
        let theme = LeagueTheme::for_league(league);
        Self {
            mode: AuraMode::Found,
            accent: tokens::GOLD,
            secondary: theme.gem,
            intensity: 1.18,
        }
    }

    pub(super) const fn podium(accent: Color) -> Self {
        Self {
            mode: AuraMode::Podium,
            accent,
            secondary: tokens::INK,
            intensity: 0.9,
        }
    }

    pub(super) const fn self_row() -> Self {
        Self {
            mode: AuraMode::Podium,
            accent: tokens::GOLD,
            secondary: tokens::ACCENT,
            intensity: 1.05,
        }
    }

    /// League-adaptive Queue CTA aura:
    /// - Ready/Idle & Hover (`live && !recover`): `AuraMode::QueueCta`
    /// - Recover (`live && recover`): calm subdued league-tinted frame
    /// - Disabled (`!live`): quiet subdued frame
    pub(crate) const fn queue_cta(league: League, live: bool, recover: bool) -> Self {
        let theme = LeagueTheme::for_league(league);
        if live && !recover {
            Self {
                mode: AuraMode::QueueCta,
                accent: theme.aura_accent,
                secondary: theme.aura_secondary,
                intensity: theme.cta_intensity,
            }
        } else if live {
            Self {
                mode: AuraMode::Disabled,
                accent: theme.metal,
                secondary: theme.gem,
                intensity: 0.52,
            }
        } else {
            Self {
                mode: AuraMode::Disabled,
                accent: tokens::MUTED,
                secondary: theme.metal,
                intensity: 0.34,
            }
        }
    }
}

/// Material handle attached once [`dress`] creates the overlay child.
#[derive(Component, Clone, Debug)]
pub(super) struct RankedAuraSurface(pub(super) Handle<RankedAuraMaterial>);

#[derive(Clone, Copy, ShaderType, Debug, PartialEq)]
pub(super) struct RankedAuraParams {
    pub(super) accent: Vec4,
    pub(super) secondary: Vec4,
    pub(super) mode: f32,
    pub(super) intensity: f32,
    pub(super) motion: f32,
    pub(super) boost: f32,
    /// How far a press has pushed the face in, 0 to 1.
    pub(super) press: f32,
    /// A click's flare ([`ClickPulse::energy`]), 1 at the click.
    pub(super) pulse: f32,
    /// Physical pixels per logical pixel where the face is drawn.
    pub(super) scale: f32,
    /// Padding to the 16-byte boundary a uniform needs.
    pub(super) pad: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct RankedAuraMaterial {
    #[uniform(0)]
    pub(super) params: RankedAuraParams,
}

impl UiMaterial for RankedAuraMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/ranked_aura.wesl".into()
    }
}

/// What the pointer is doing to a face, as its light reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Touch {
    /// The hover's warmth, 0 to 1.
    pub(super) boost: f32,
    /// The press's depth, 0 to 1.
    pub(super) press: f32,
    /// The click's flare, 1 at the click and falling.
    pub(super) pulse: f32,
}

impl Touch {
    /// From the face's [`Feel`] (its warmth is negative under a press) and
    /// its [`ClickPulse`], where it has them.
    fn of(feel: Option<&Feel>, pulse: Option<&ClickPulse>) -> Self {
        let warmth = feel.map_or(0.0, |f| f.warmth);
        Self {
            boost: warmth.clamp(0.0, 1.0),
            press: (-warmth).clamp(0.0, 1.0),
            pulse: pulse.map_or(0.0, |p| p.energy.clamp(0.0, 1.0)),
        }
    }
}

fn build_params(aura: RankedAura, touch: Touch, scale: f32, still: bool) -> RankedAuraParams {
    RankedAuraParams {
        accent: aura.accent.to_linear().to_vec4(),
        secondary: aura.secondary.to_linear().to_vec4(),
        mode: aura.mode.as_f32(),
        intensity: aura.intensity,
        motion: if still { 0.0 } else { 1.0 },
        boost: touch.boost.clamp(0.0, 1.0),
        press: touch.press.clamp(0.0, 1.0),
        pulse: touch.pulse.clamp(0.0, 1.0),
        scale: if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        },
        pad: 0.0,
    }
}

/// Physical pixels per logical pixel where the UI is drawn: the window's
/// scale times the UI's own. A face laid out already says it itself
/// ([`ComputedNode::inverse_scale_factor`]); this is for the frame it is
/// dressed in, before its first layout.
fn screen_scale(window: Option<&Window>, ui: Option<&UiScale>) -> f32 {
    window.map_or(1.0, Window::scale_factor) * ui.map_or(1.0, |s| s.0)
}

/// The radius of a node's padding box, which is where its light lies: each
/// corner's own radius less the border beside it, where both are pixels.
/// With the node's outer radius the light's corners stood off the border's
/// inner edge, and a line drawn along that edge left it at every corner.
fn padding_box_radius(node: &Node) -> BorderRadius {
    let within = |corner: CornerRadius, beside: Val, above: Val| match (corner, beside, above) {
        (
            CornerRadius {
                x: Val::Px(r),
                y: Val::Auto,
            },
            Val::Px(a),
            Val::Px(b),
        ) => CornerRadius::from(Val::Px((r - a.max(b)).max(0.0))),
        _ => corner,
    };
    let (radius, border) = (node.border_radius, node.border);
    BorderRadius {
        top_left: within(radius.top_left, border.left, border.top),
        top_right: within(radius.top_right, border.right, border.top),
        bottom_right: within(radius.bottom_right, border.right, border.bottom),
        bottom_left: within(radius.bottom_left, border.left, border.bottom),
    }
}

type Undressed = (With<RankedAura>, Without<RankedAuraSurface>);
type DressFaces<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static RankedAura,
        Option<&'static Feel>,
        Option<&'static ClickPulse>,
        Option<&'static Node>,
    ),
    Undressed,
>;

fn dress(
    mut commands: Commands,
    prefs: Option<Res<crate::prefs::Prefs>>,
    faces: DressFaces<'_, '_>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    materials: Option<ResMut<Assets<RankedAuraMaterial>>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    if faces.is_empty() {
        return;
    }
    let still = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    let scale = screen_scale(windows.iter().next(), ui_scale.as_deref());
    for (entity, aura, feel, pulse, node) in &faces {
        let radius = node.map_or_else(
            || BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
            padding_box_radius,
        );
        let handle = materials.add(RankedAuraMaterial {
            params: build_params(*aura, Touch::of(feel, pulse), scale, still),
        });
        let mat_handle = handle.clone();
        commands
            .entity(entity)
            .queue_silenced(move |mut face: EntityWorldMut| {
                if face.contains::<RankedAuraSurface>() {
                    return;
                }
                let overlay = face.world_scope(|world| {
                    world
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                right: Val::Px(0.0),
                                top: Val::Px(0.0),
                                bottom: Val::Px(0.0),
                                border_radius: radius,
                                ..default()
                            },
                            MaterialNode(mat_handle),
                            Pickable::IGNORE,
                        ))
                        .id()
                });
                face.insert(RankedAuraSurface(handle))
                    .insert_children(0, &[overlay]);
            });
    }
}

type AuraFaceQuery<'w, 's> = Query<
    'w,
    's,
    (
        Ref<'static, RankedAura>,
        &'static RankedAuraSurface,
        Option<Ref<'static, Feel>>,
        Option<Ref<'static, ClickPulse>>,
        Option<Ref<'static, ComputedNode>>,
    ),
>;

/// Writes a face's light where its aura, the pointer's touch on it, its
/// scale or the motion preference changed; never at rest.
fn drive(
    prefs: Option<Res<crate::prefs::Prefs>>,
    faces: AuraFaceQuery<'_, '_>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    materials: Option<ResMut<Assets<RankedAuraMaterial>>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let switched = prefs.as_ref().is_some_and(Res::is_changed);
    let still = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    for (aura, surface, feel, pulse, computed) in &faces {
        let touched = feel.as_ref().is_some_and(Ref::is_changed)
            || pulse.as_ref().is_some_and(Ref::is_changed);
        let laid_out = computed.as_ref().is_some_and(Ref::is_changed);
        if !switched && !aura.is_changed() && !touched && !laid_out {
            continue;
        }
        // A face not laid out yet has no size and no scale of its own.
        let scale = computed
            .as_deref()
            .filter(|c| c.size().x > 0.0 && c.inverse_scale_factor() > 0.0)
            .map_or_else(
                || screen_scale(windows.iter().next(), ui_scale.as_deref()),
                |c| c.inverse_scale_factor().recip(),
            );
        let next = build_params(
            *aura,
            Touch::of(feel.as_deref(), pulse.as_deref()),
            scale,
            still,
        );
        if let Some(mat) = materials.get(&surface.0)
            && mat.params != next
            && let Some(mut mat) = materials.get_mut(&surface.0)
        {
            mat.params = next;
        }
    }
}

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    // Before the UI's own sets and before the asset events are sent, so a
    // face dressed this frame, or touched this frame, is drawn with this
    // frame's light and not a frame later (`crates/baylee-client/CLAUDE.md`
    // §"Frames and graphics settings").
    app.add_plugins(UiMaterialPlugin::<RankedAuraMaterial>::default())
        .add_systems(
            PostUpdate,
            (dress, drive)
                .chain()
                .before(bevy::ui::UiSystems::Prepare)
                .before(bevy::ui::UiSystems::Content)
                .before(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::Stack)
                .before(bevy::asset::AssetEventSystems)
                .run_if(in_state(crate::DuelPhase::Closed)),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHADER: &str =
        include_str!("../../../../baylee-client-table/src/shaders/ranked_aura.wesl");

    /// The body of `fn name(…) … { … }` in the shader, signature included.
    fn shader_fn(name: &str) -> &'static str {
        let head = format!("\nfn {name}(");
        let start = SHADER
            .find(&head)
            .unwrap_or_else(|| panic!("no `fn {name}` in the shader"));
        let end = SHADER[start + 1..]
            .find("\n}\n")
            .unwrap_or_else(|| panic!("`fn {name}` does not end"));
        &SHADER[start + 1..start + 1 + end + 2]
    }

    fn rest(aura: RankedAura) -> RankedAuraParams {
        build_params(aura, Touch::default(), 1.0, false)
    }

    fn hovered(aura: RankedAura, boost: f32) -> RankedAuraParams {
        let touch = Touch {
            boost,
            ..Touch::default()
        };
        build_params(aura, touch, 1.0, false)
    }

    #[test]
    fn ranked_aura_shader_validates_under_naga() {
        // What the imports bring in, in the shapes bevy and `noise.wesl`
        // declare them.
        let prelude = format!(
            "
struct Globals {{
    time: f32,
    delta_time: f32,
    frame_count: u32,
}}
struct UiVertexOutput {{
    @location(0) uv: vec2<f32>,
    @location(1) border_widths: vec4<f32>,
    @location(2) border_radius_x: vec4<f32>,
    @location(3) border_radius_y: vec4<f32>,
    @location(4) @interpolate(flat) size: vec2<f32>,
    @builtin(position) position: vec4<f32>,
}}
{}",
            include_str!("../../../../baylee-client-table/src/shaders/noise.wesl")
        );
        crate::cardmat::testing::check_wgsl(SHADER, &prelude);
    }

    /// The flicker under the pointer (owner, 04.12.2026): the sheen's pace
    /// followed the hover, so its place was the clock times a factor that
    /// was easing, and it stood somewhere else on every frame of the ease.
    /// Now the clock is read only where the pointer is not known, and the
    /// plaque is drawn only from what was read there.
    #[test]
    fn the_pointer_never_reaches_the_plaque_s_clock() {
        for clocked in ["plaque_clock", "plaque_motes"] {
            let body = shader_fn(clocked);
            assert!(
                body.contains("t: f32") && !body.contains("params."),
                "`{clocked}` reads the clock and must not read the pointer"
            );
        }
        let plaque = shader_fn("plaque");
        assert!(
            plaque.contains("params.boost") && plaque.contains("clock: PlaqueClock"),
            "`plaque` is where the pointer's light is drawn, from the clock's phases"
        );
        assert!(
            !plaque.contains("globals")
                && !plaque.contains(" t: f32")
                && !plaque.contains("(t: f32"),
            "`plaque` has no clock of its own to scale by the pointer"
        );
    }

    /// `globals.time` wraps to zero after an hour. A phase is the clock
    /// over a period, so a period the hour is a whole multiple of stands
    /// in the same place before the wrap and after it.
    #[test]
    fn the_plaque_s_clock_wraps_unseen() {
        const HOUR: f32 = 3600.0;
        let whole = |turns: f32| (turns - turns.round()).abs() < 1e-3;
        for period in [
            "BREATH_PERIOD",
            "SHEEN_PERIOD",
            "SURGE_PERIOD",
            "LAP_PERIOD",
            "WINK_PERIOD",
        ] {
            let seconds = crate::cardmat::testing::wgsl_const(SHADER, period);
            assert!(
                seconds > 0.0 && whole(HOUR / seconds),
                "{period} = {seconds} s does not divide the hour"
            );
        }
        // A mote's pace is a number of climbs an hour, and every column's
        // is whole: the base and the step between columns both are.
        for climbs in ["MOTE_CLIMBS", "MOTE_CLIMB_STEP"] {
            let an_hour = crate::cardmat::testing::wgsl_const(SHADER, climbs);
            assert!(an_hour > 0.0 && whole(an_hour), "{climbs} = {an_hour}");
        }
        assert!(
            shader_fn("plaque_motes").contains("t * climbs / 3600.0"),
            "a mote's age is its climbs an hour over the clock's hour"
        );
    }

    /// The light is drawn where the button's own ornaments are: the
    /// channel's light between the frame and the hairline, the jewels'
    /// glow on the corner studs.
    #[test]
    fn the_plaque_s_light_lies_on_the_button_s_ornaments() {
        use super::super::queue;
        let channel = crate::cardmat::testing::wgsl_const(SHADER, "CHANNEL");
        assert!((channel - queue::CTA_HAIRLINE_INSET).abs() < 1e-4);
        let stud = crate::cardmat::testing::wgsl_const(SHADER, "STUD");
        assert!((stud - queue::cta_stud_centre()).abs() < 1e-4);
    }

    #[test]
    fn the_light_s_corners_follow_the_border_s_inner_edge() {
        let framed = Node {
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(10.0)),
            ..default()
        };
        assert_eq!(padding_box_radius(&framed), BorderRadius::all(Val::Px(8.0)));
        // No border, a pill and a relative radius are left as they are.
        for node in [
            Node {
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            Node {
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            Node {
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
        ] {
            let inner = padding_box_radius(&node);
            if node.border_radius == BorderRadius::MAX {
                assert!(matches!(inner.top_left.x, Val::Px(r) if r > 1.0e6));
            } else {
                assert_eq!(inner, node.border_radius);
            }
        }
        // A border wider than the radius leaves a square corner, not a
        // negative one.
        let thick = Node {
            border: UiRect::all(Val::Px(4.0)),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            ..default()
        };
        assert_eq!(padding_box_radius(&thick), BorderRadius::all(Val::Px(0.0)));
    }

    #[test]
    fn every_league_has_a_distinct_theme_and_all_scenario_modes_map_cleanly() {
        let all = [
            League::Unranked,
            League::Paper,
            League::Wood,
            League::Iron,
            League::Bronze,
            League::Silver,
            League::Gold,
            League::Platinum,
            League::Diamond,
            League::Master,
            League::Grandmaster,
            League::Champion,
        ];
        let themes: Vec<LeagueTheme> = all.into_iter().map(LeagueTheme::for_league).collect();
        for i in 0..themes.len() {
            for j in (i + 1)..themes.len() {
                assert_ne!(
                    themes[i].aura_accent, themes[j].aura_accent,
                    "{:?} and {:?} must have distinct aura accent colours",
                    all[i], all[j]
                );
            }
        }

        let search = rest(RankedAura::search(League::Diamond));
        assert!((search.mode - 0.0).abs() < f32::EPSILON);

        let found = rest(RankedAura::found(League::Master));
        assert!((found.mode - 1.0).abs() < f32::EPSILON);

        let podium = hovered(RankedAura::self_row(), 0.5);
        assert!((podium.mode - 2.0).abs() < f32::EPSILON);

        let ready = rest(RankedAura::queue_cta(League::Gold, true, false));
        assert!((ready.mode - 3.0).abs() < f32::EPSILON);
        assert!((ready.boost - 0.0).abs() < f32::EPSILON);

        let lit = hovered(RankedAura::queue_cta(League::Gold, true, false), 1.0);
        assert!((lit.mode - 3.0).abs() < f32::EPSILON);
        assert!((lit.boost - 1.0).abs() < f32::EPSILON);

        let recover = rest(RankedAura::queue_cta(League::Gold, true, true));
        assert!((recover.mode - 4.0).abs() < f32::EPSILON);

        let disabled = rest(RankedAura::queue_cta(League::Gold, false, false));
        assert!((disabled.mode - 4.0).abs() < f32::EPSILON);
    }

    /// One warmth carries the hover and the press ([`Feel::warmth`]): the
    /// light reads them apart, and a click's flare beside them.
    #[test]
    fn the_light_reads_hover_press_and_click_apart() {
        let cta = RankedAura::queue_cta(League::Gold, true, false);
        let mut feel = Feel::new(tokens::CONTROL);
        let mut pulse = cta_pulse();

        feel.warmth = 0.6;
        let over = Touch::of(Some(&feel), Some(&pulse));
        assert_eq!((over.boost, over.press, over.pulse), (0.6, 0.0, 0.0));

        feel.warmth = -0.8;
        pulse.energy = 1.0;
        let down = Touch::of(Some(&feel), Some(&pulse));
        assert_eq!((down.boost, down.press, down.pulse), (0.0, 0.8, 1.0));

        let params = build_params(cta, down, 2.0, false);
        assert_eq!((params.press, params.pulse, params.scale), (0.8, 1.0, 2.0));
        // A face with neither answers nothing, and a scale that is no scale
        // is one.
        assert_eq!(Touch::of(None, None), Touch::default());
        assert_eq!(build_params(cta, down, 0.0, false).scale, 1.0);
        assert_eq!(build_params(cta, down, f32::NAN, false).scale, 1.0);
    }

    fn cta_pulse() -> ClickPulse {
        LeagueTheme::for_league(League::Gold).click_pulse()
    }

    #[test]
    fn ranked_aura_respects_reduce_motion_and_does_zero_writes_at_rest() {
        let cta = RankedAura::queue_cta(League::Platinum, true, false);
        let moving = hovered(cta, 0.75);
        assert!((moving.mode - 3.0).abs() < f32::EPSILON);
        assert!((moving.motion - 1.0).abs() < f32::EPSILON);
        assert!((moving.boost - 0.75).abs() < f32::EPSILON);

        let still = build_params(
            cta,
            Touch {
                boost: 0.75,
                ..Touch::default()
            },
            1.0,
            true,
        );
        assert!((still.motion - 0.0).abs() < f32::EPSILON);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<RankedAuraMaterial>()
            .insert_resource(crate::prefs::Prefs::default())
            .add_systems(Update, drive);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<RankedAuraMaterial>>()
            .add(RankedAuraMaterial { params: rest(cta) });
        let face = app
            .world_mut()
            .spawn((
                cta,
                RankedAuraSurface(handle.clone()),
                Feel::new(tokens::CONTROL),
                cta_pulse(),
            ))
            .id();
        app.update();
        app.update();
        let drain_modified = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Messages<AssetEvent<RankedAuraMaterial>>>()
                .drain()
                .filter(|e| matches!(e, AssetEvent::Modified { .. }))
                .count()
        };
        let _ = drain_modified(&mut app);
        app.update();
        app.update();
        assert_eq!(
            drain_modified(&mut app),
            0,
            "aura at rest must write nothing"
        );

        app.world_mut().get_mut::<Feel>(face).unwrap().warmth = 0.8;
        app.update();
        assert!(drain_modified(&mut app) > 0, "hover warmth updates aura");
        let params = |app: &App| {
            app.world()
                .resource::<Assets<RankedAuraMaterial>>()
                .get(&handle)
                .unwrap()
                .params
        };
        assert!((params(&app).boost - 0.8).abs() < f32::EPSILON);

        // A click's flare reaches the light too, and so does the press.
        app.world_mut().get_mut::<ClickPulse>(face).unwrap().energy = 0.5;
        app.world_mut().get_mut::<Feel>(face).unwrap().warmth = -1.0;
        app.update();
        assert!(drain_modified(&mut app) > 0, "a click updates the aura");
        let pressed = params(&app);
        assert!((pressed.pulse - 0.5).abs() < f32::EPSILON);
        assert!((pressed.press - 1.0).abs() < f32::EPSILON && pressed.boost == 0.0);

        // Touched again with nothing changed in it: read, compared, not
        // written.
        app.world_mut().get_mut::<Feel>(face).unwrap().set_changed();
        app.update();
        assert_eq!(drain_modified(&mut app), 0, "an equal light is not written");
    }
}
