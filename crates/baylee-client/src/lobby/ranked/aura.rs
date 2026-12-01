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
    /// League-adaptive Queue CTA ("Gegner suchen"): Ready/Idle breathing sheen &
    /// subtle rim, plus Hover bright surge + orbiting specular edge glint via `boost`.
    QueueCta,
    /// Subdued calm satin frame for Disabled or Recover states.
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
    #[must_use]
    pub(crate) const fn for_league(league: League) -> Self {
        match league {
            League::Unranked => Self {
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
            },
            League::Paper => Self {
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
            },
            League::Wood => Self {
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
            },
            League::Iron => Self {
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
            },
            League::Bronze => Self {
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
            },
            League::Silver => Self {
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
            },
            League::Gold => Self {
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
            },
            League::Platinum => Self {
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
            },
            League::Diamond => Self {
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
            },
            League::Master => Self {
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
            },
            League::Grandmaster => Self {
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
            },
            League::Champion => Self {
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
            },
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
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct RankedAuraMaterial {
    #[uniform(0)]
    pub(super) params: RankedAuraParams,
}

impl UiMaterial for RankedAuraMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/shaders/ranked_aura.wesl".into()
    }
}

fn build_params(aura: RankedAura, boost: f32, still: bool) -> RankedAuraParams {
    RankedAuraParams {
        accent: aura.accent.to_linear().to_vec4(),
        secondary: aura.secondary.to_linear().to_vec4(),
        mode: aura.mode.as_f32(),
        intensity: aura.intensity,
        motion: if still { 0.0 } else { 1.0 },
        boost: boost.clamp(0.0, 1.0),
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
        Option<&'static Node>,
    ),
    Undressed,
>;

fn dress(
    mut commands: Commands,
    prefs: Option<Res<crate::prefs::Prefs>>,
    faces: DressFaces<'_, '_>,
    materials: Option<ResMut<Assets<RankedAuraMaterial>>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let still = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    for (entity, aura, feel, node) in &faces {
        let radius = node.map_or_else(
            || BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
            |n| n.border_radius,
        );
        let boost = feel.map_or(0.0, |f| f.warmth.clamp(0.0, 1.0));
        let handle = materials.add(RankedAuraMaterial {
            params: build_params(*aura, boost, still),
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
    ),
>;

fn drive(
    prefs: Option<Res<crate::prefs::Prefs>>,
    faces: AuraFaceQuery<'_, '_>,
    materials: Option<ResMut<Assets<RankedAuraMaterial>>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let switched = prefs.as_ref().is_some_and(Res::is_changed);
    let still = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    for (aura, surface, feel) in &faces {
        let feel_changed = feel.as_ref().is_some_and(Ref::is_changed);
        if !switched && !aura.is_changed() && !feel_changed {
            continue;
        }
        let boost = feel.as_deref().map_or(0.0, |f| f.warmth.clamp(0.0, 1.0));
        let next = build_params(*aura, boost, still);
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
    app.add_plugins(UiMaterialPlugin::<RankedAuraMaterial>::default())
        .add_systems(
            PostUpdate,
            (dress, drive)
                .chain()
                .before(bevy::ui::UiSystems::Prepare)
                .run_if(in_state(crate::DuelPhase::Closed)),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranked_aura_shader_validates_under_naga() {
        let prelude = r"
struct Globals {
    time: f32,
    delta_time: f32,
    frame_count: u32,
}
struct UiVertexOutput {
    @location(0) uv: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) border_radius_x: vec4<f32>,
}
";
        let raw = include_str!("../../shaders/ranked_aura.wesl");
        let stripped: String = raw
            .lines()
            .filter(|line| !line.trim_start().starts_with("import "))
            .collect::<Vec<_>>()
            .join("\n");
        crate::cardmat::tests::check_wgsl(&stripped, prelude);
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

        let search = build_params(RankedAura::search(League::Diamond), 0.0, false);
        assert!((search.mode - 0.0).abs() < f32::EPSILON);

        let found = build_params(RankedAura::found(League::Master), 0.0, false);
        assert!((found.mode - 1.0).abs() < f32::EPSILON);

        let podium = build_params(RankedAura::self_row(), 0.5, false);
        assert!((podium.mode - 2.0).abs() < f32::EPSILON);

        let ready = build_params(RankedAura::queue_cta(League::Gold, true, false), 0.0, false);
        assert!((ready.mode - 3.0).abs() < f32::EPSILON);
        assert!((ready.boost - 0.0).abs() < f32::EPSILON);

        let hovered = build_params(RankedAura::queue_cta(League::Gold, true, false), 1.0, false);
        assert!((hovered.mode - 3.0).abs() < f32::EPSILON);
        assert!((hovered.boost - 1.0).abs() < f32::EPSILON);

        let recover = build_params(RankedAura::queue_cta(League::Gold, true, true), 0.0, false);
        assert!((recover.mode - 4.0).abs() < f32::EPSILON);

        let disabled = build_params(
            RankedAura::queue_cta(League::Gold, false, false),
            0.0,
            false,
        );
        assert!((disabled.mode - 4.0).abs() < f32::EPSILON);
    }

    #[test]
    fn ranked_aura_respects_reduce_motion_and_does_zero_writes_at_rest() {
        let cta = RankedAura::queue_cta(League::Platinum, true, false);
        let moving = build_params(cta, 0.75, false);
        assert!((moving.mode - 3.0).abs() < f32::EPSILON);
        assert!((moving.motion - 1.0).abs() < f32::EPSILON);
        assert!((moving.boost - 0.75).abs() < f32::EPSILON);

        let still = build_params(cta, 0.75, true);
        assert!((still.motion - 0.0).abs() < f32::EPSILON);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<RankedAuraMaterial>()
            .insert_resource(crate::prefs::Prefs::default())
            .add_systems(Update, drive);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<RankedAuraMaterial>>()
            .add(RankedAuraMaterial {
                params: build_params(cta, 0.0, false),
            });
        let face = app
            .world_mut()
            .spawn((
                cta,
                RankedAuraSurface(handle.clone()),
                Feel::new(tokens::CONTROL),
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
    }
}
