//! Ranked surface and portrait treatment for the two in-game seat palettes.
use super::RankArt;
use baylee_core::ids::PlayerId;
use bevy::{
    asset::embedded_asset,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// Public player and deck decoration associated with a seat.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Standing {
    /// Player's ranked portrait frame.
    pub player: Option<RankArt>,
    /// Deck's ranked trim.
    pub deck: Option<RankArt>,
}

/// Ranked decoration supplied by the account client for the current table.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq)]
pub struct Standings(pub [Standing; 8]);

impl Standings {
    /// The standing that was made available for this seat.
    pub fn of(&self, player: PlayerId) -> Standing {
        self.0
            .get(usize::from(player.get()))
            .copied()
            .unwrap_or_default()
    }
}

/// Linear metal and ornament density for a battlefield or deck corner.
pub fn trim(art: Option<RankArt>) -> Vec4 {
    let Some(art) = art.filter(|art| art.tier < super::catalog::UNRANKED) else {
        return Vec4::ZERO;
    };
    let metal = super::linear(art.colours().0);
    let podium = if art.podium == 0 {
        0.0
    } else {
        f32::from(4 - art.podium) * 0.18
    };
    let richness = 0.18 + 0.082 * f32::from(art.tier) + 0.035 * f32::from(art.step()) + podium;
    metal.truncate().extend(richness)
}

#[derive(Component)]
struct PaletteSurface(PlayerId);

#[derive(Component)]
struct PortraitFrame {
    player: PlayerId,
    disc: Entity,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct PaletteMaterial {
    #[uniform(0)]
    params: PaletteParams,
}

#[derive(Clone, Copy, PartialEq, ShaderType)]
struct PaletteParams {
    trim: Vec4,
    /// Turn, priority and motion.
    signals: Vec3,
}

impl UiMaterial for PaletteMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/rank_art/table_palette.wesl".into()
    }
}

pub(crate) fn surface(commands: &mut Commands, parent: Entity, player: PlayerId) {
    let surface = commands
        .spawn((
            PaletteSurface(player),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).insert_children(0, &[surface]);
}

pub(crate) fn portrait_frame(commands: &mut Commands, disc: Entity, player: PlayerId, size: f32) {
    // The rank design has an open centre. It sits over the face so its
    // engraving stays visible on every photograph and monogram.
    let frame = commands
        .spawn((
            PortraitFrame { player, disc },
            Node {
                position_type: PositionType::Absolute,
                width: px(size),
                height: px(size),
                left: px(0),
                top: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(disc).add_child(frame);
}

pub(crate) fn name_parts(called: &str) -> (String, Option<String>) {
    let Some((name, tail)) = called.rsplit_once('#') else {
        return (called.to_owned(), None);
    };
    let tag = tail.trim_end_matches(')');
    if !(4..=8).contains(&tag.len()) || !tag.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return (called.to_owned(), None);
    }
    (
        format!("{name}{}", &tail[tag.len()..]),
        Some(format!("#{tag}")),
    )
}

fn dress_portraits(
    mut commands: Commands,
    standings: Res<Standings>,
    frames: Query<(Entity, Ref<PortraitFrame>, Option<&RankArt>)>,
    discs: Query<&crate::shellkit::avatar::Avatar>,
) {
    for (entity, frame, current) in &frames {
        if !frame.is_added() && !standings.is_changed() {
            continue;
        }
        let art = standings.of(frame.player).player;
        if art.as_ref() == current {
            continue;
        }
        if let Some(art) = art {
            commands.entity(entity).insert(art);
        } else {
            commands
                .entity(entity)
                .remove::<(RankArt, MaterialNode<super::Material>)>();
        }
        if let Ok(avatar) = discs.get(frame.disc) {
            let scale = art.map_or(1.0, RankArt::portrait_scale);
            commands
                .entity(avatar.plate)
                .try_insert(UiTransform::from_scale(Vec2::splat(scale)));
        }
    }
}

fn light_palettes(
    mut commands: Commands,
    mut assets: ResMut<Assets<PaletteMaterial>>,
    surfaces: Query<(
        Entity,
        &PaletteSurface,
        Option<&MaterialNode<PaletteMaterial>>,
    )>,
    standings: Res<Standings>,
    (duel, wait, prefs, time): (
        Res<crate::Duel>,
        Option<Res<crate::hud::WaitPace>>,
        Res<crate::prefs::Prefs>,
        Res<Time>,
    ),
) {
    let still = prefs.all().reduce_motion;
    let ease = if still {
        1.0
    } else {
        1.0 - (-6.5 * time.delta_secs()).exp()
    };
    for (entity, seat, material) in &surfaces {
        let view = duel.view.as_ref();
        let turn = view.is_some_and(|view| view.active == seat.0);
        let priority =
            view.is_some_and(|view| crate::hud::rail::shows_awaited(view, wait.as_deref(), seat.0));
        let target = Vec3::new(
            if turn { 1.0 } else { 0.0 },
            if priority { 1.0 } else { 0.0 },
            if still { 0.0 } else { 1.0 },
        );
        let metal = trim(standings.of(seat.0).player);
        if let Some(handle) = material {
            let Some(current) = assets.get(handle) else {
                continue;
            };
            let mut signals = current.params.signals.lerp(target, ease);
            for axis in 0..2 {
                if (signals[axis] - target[axis]).abs() < 0.001 {
                    signals[axis] = target[axis];
                }
            }
            signals.z = target.z;
            let next = PaletteParams {
                trim: metal,
                signals,
            };
            if current.params != next
                && let Some(mut material) = assets.get_mut(handle)
            {
                material.params = next;
            }
        } else {
            let handle = assets.add(PaletteMaterial {
                params: PaletteParams {
                    trim: metal,
                    signals: target,
                },
            });
            commands.entity(entity).insert(MaterialNode(handle));
        }
    }
}

pub(crate) fn install(app: &mut App) {
    app.init_resource::<Standings>();
    if app.get_sub_app(bevy::render::RenderApp).is_none() {
        return;
    }
    embedded_asset!(app, "table_palette.wesl");
    app.add_plugins(UiMaterialPlugin::<PaletteMaterial>::default())
        .add_systems(
            PostUpdate,
            (dress_portraits, light_palettes)
                .before(super::Dress)
                .before(bevy::asset::AssetEventSystems)
                .before(bevy::ui::UiSystems::Prepare)
                .before(bevy::ui::UiSystems::Content)
                .before(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::Stack),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ranked_corners_grow_with_divisions_and_champion_places() {
        let density = |league, division, place| trim(RankArt::frame(league, division, place)).w;
        assert!(density("silver", Some(1), None) > density("silver", Some(3), None));
        let champion =
            [None, Some(3), Some(2), Some(1)].map(|place| density("champion", None, place));
        assert!(champion.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(trim(None), Vec4::ZERO);
    }

    #[test]
    fn the_palette_shader_parses() {
        let prelude = "struct Globals {time:f32}; struct UiVertexOutput { @builtin(position) position:vec4<f32>, @location(0) uv:vec2<f32>, @location(1) size:vec2<f32> };";
        crate::cardmat::tests::check_wgsl(include_str!("table_palette.wesl"), prelude);
    }
}
