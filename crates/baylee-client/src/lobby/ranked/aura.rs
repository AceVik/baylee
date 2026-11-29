//! Shader-driven visual aura for Ranked matchmaking search and leaderboard
//! podium highlights (`shaders/ranked_aura.wesl`).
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
    /// Active matchmaking search radar (expanding sonar rings + scan arc).
    Search,
    /// Match found celebration halo & sheen.
    Found,
    /// Leaderboard podium (top 3) or league crest shimmer.
    Podium,
}

impl AuraMode {
    const fn as_f32(self) -> f32 {
        match self {
            Self::Search => 0.0,
            Self::Found => 1.0,
            Self::Podium => 2.0,
        }
    }
}

/// Marker placed on a Ranked UI panel/row that wears an animated aura overlay.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct RankedAura {
    pub(super) mode: AuraMode,
    pub(super) accent: Color,
    pub(super) secondary: Color,
    pub(super) intensity: f32,
}

impl RankedAura {
    pub(super) const fn search() -> Self {
        Self {
            mode: AuraMode::Search,
            accent: tokens::ACCENT,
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
            .queue(move |mut face: EntityWorldMut| {
                if face.contains::<RankedAuraSurface>() {
                    return;
                }
                let parent = face.id();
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
                            ZIndex(-1),
                            Pickable::IGNORE,
                        ))
                        .id()
                });
                face.insert(RankedAuraSurface(handle));
                face.world_scope(|world| {
                    world.entity_mut(parent).add_child(overlay);
                });
            });
    }
}

fn drive(
    prefs: Option<Res<crate::prefs::Prefs>>,
    faces: Query<(&RankedAura, &RankedAuraSurface, Option<&Feel>)>,
    materials: Option<ResMut<Assets<RankedAuraMaterial>>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let still = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    for (aura, surface, feel) in &faces {
        let boost = feel.map_or(0.0, |f| f.warmth.clamp(0.0, 1.0));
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
