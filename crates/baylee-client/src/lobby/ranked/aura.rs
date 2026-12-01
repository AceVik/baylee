//! Shader-driven visual aura for Ranked matchmaking search, queue CTA and
//! leaderboard podium highlights (`shaders/ranked_aura.wesl`).
//!
//! Headless tests have no asset server/render world: [`install`] registers the
//! UI material only when an [`AssetServer`] is present, and [`dress`] is a
//! no-op without one.
use crate::ambience::Feel;
use crate::shellkit::{px_fixed, tokens};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// Visual mode rendered by `shaders/ranked_aura.wesl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AuraMode {
    /// Active matchmaking search with firelight and embers.
    Search,
    /// Match found celebration halo & sheen.
    Found,
    /// Leaderboard podium (top 3) or self-row metallic shimmer.
    Podium,
    /// Ornate Ranked queue CTA ("Gegner suchen") ember/gold shimmer.
    QueueCta,
}

impl AuraMode {
    const fn as_f32(self) -> f32 {
        match self {
            Self::Search => 0.0,
            Self::Found => 1.0,
            Self::Podium => 2.0,
            Self::QueueCta => 3.0,
        }
    }
}

/// Marker placed on a Ranked UI panel/row/button that wears an animated aura overlay.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct RankedAura {
    pub(super) mode: AuraMode,
    pub(super) accent: Color,
    pub(super) secondary: Color,
    pub(super) intensity: f32,
}

impl RankedAura {
    pub(super) const fn search() -> Self {
        Self {
            mode: AuraMode::Search,
            accent: Color::srgb(0.76, 0.32, 0.16),
            secondary: tokens::GOLD,
            intensity: 1.0,
        }
    }

    pub(super) const fn found() -> Self {
        Self {
            mode: AuraMode::Found,
            accent: tokens::GOLD,
            secondary: tokens::ACCENT,
            intensity: 1.15,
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

    pub(super) const fn queue_cta(live: bool) -> Self {
        if live {
            Self {
                mode: AuraMode::QueueCta,
                accent: Color::srgb(0.84, 0.42, 0.14),
                secondary: tokens::GOLD,
                intensity: 1.08,
            }
        } else {
            Self {
                mode: AuraMode::QueueCta,
                accent: tokens::MUTED,
                secondary: tokens::BORDER,
                intensity: 0.18,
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
            .join(
                "
",
            );
        crate::cardmat::tests::check_wgsl(&stripped, prelude);
    }

    #[test]
    fn ranked_aura_respects_reduce_motion_and_does_zero_writes_at_rest() {
        let cta = RankedAura::queue_cta(true);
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
