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

/// One shared embedded engraving for the palette, mat and library materials.
#[derive(Resource)]
pub(crate) struct Engravings(pub Handle<Image>);

/// One-based tile, reflection period, division step and relief. Tile zero
/// is transparent. The exporter writes base leagues before earned divisions.
pub fn trim(art: Option<RankArt>) -> Vec4 {
    let Some(art) = art.filter(|art| art.tier < super::catalog::UNRANKED) else {
        return Vec4::ZERO;
    };
    let style = super::catalog::STYLES[usize::from(art.tier)];
    let first = 1 + super::catalog::STYLES[..usize::from(art.tier)]
        .iter()
        .map(|s| 1 + s.divisions)
        .sum::<u8>();
    let tile = first
        + if art.podium == 0 {
            art.step()
        } else {
            4 - art.podium
        };
    let podium = if art.podium == 0 {
        0.0
    } else {
        f32::from(4 - art.podium) * 0.18
    };
    let richness = 0.18 + 0.082 * f32::from(art.tier) + 0.035 * f32::from(art.step()) + podium;
    Vec4::new(
        f32::from(tile),
        f32::from(style.period),
        f32::from(art.step()),
        richness,
    )
}

#[derive(Component)]
struct PaletteSurface(PlayerId, bool);

/// This avatar already carries the seat's format-specific frame.
#[derive(Component)]
pub struct TablePortrait;

pub(crate) fn detail_frame(commands: &mut Commands, parent: Entity, player: PlayerId) {
    commands.spawn((
        PaletteSurface(player, true),
        Node {
            position_type: PositionType::Absolute,
            left: px(-1),
            right: px(-1),
            top: px(-1),
            bottom: px(-1),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(parent),
    ));
}

#[derive(Component)]
struct PortraitFrame {
    player: PlayerId,
    disc: Entity,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct PaletteMaterial {
    #[uniform(0)]
    params: PaletteParams,
    #[texture(1)]
    #[sampler(2)]
    engraving: Handle<Image>,
}

#[derive(Clone, Copy, PartialEq, ShaderType)]
struct PaletteParams {
    trim: Vec4,
    metal: Vec4,
    /// Turn, priority, motion and detail-panel mode.
    signals: Vec4,
}

impl UiMaterial for PaletteMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/rank_art/table_palette.wesl".into()
    }
}

pub(crate) fn surface(
    commands: &mut Commands,
    parent: Entity,
    player: PlayerId,
    height: f32,
    inset: f32,
) {
    let surface = commands
        .spawn((
            PaletteSurface(player, false),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(inset),
                height: px(height),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).insert_children(0, &[surface]);
}

/// The socket stays the same size for a signed-in player, guest or bot.
pub(crate) fn portrait_socket(
    commands: &mut Commands,
    fonts: &crate::hud::UiFonts,
    player: PlayerId,
    handle: Option<&str>,
    size: f32,
    quiet: bool,
    fallback: char,
) -> Entity {
    let disc = if let Some(handle) = handle {
        crate::shellkit::avatar::disc_as(commands, fonts, handle, size, quiet)
    } else {
        commands
            .spawn((
                Node {
                    width: px(size),
                    height: px(size),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![(
                    Text::new(fallback.to_string()),
                    crate::hud::icon_tf(fonts, size * 0.35),
                    TextColor(Color::srgb(0.73, 0.81, 0.91)),
                    Pickable::IGNORE
                )],
            ))
            .id()
    };
    commands.entity(disc).insert(TablePortrait);
    portrait_frame(commands, disc, player, size);
    disc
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
    atlas: Res<Engravings>,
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
        let target = Vec4::new(
            if turn { 1.0 } else { 0.0 },
            if priority { 1.0 } else { 0.0 },
            if still { 0.0 } else { 1.0 },
            if seat.1 { 1.0 } else { 0.0 },
        );
        let art = standings.of(seat.0).player;
        let design = trim(art);
        let metal = art.map_or(Vec4::new(0.16, 0.22, 0.32, 1.), |a| {
            super::linear(a.colours().0)
        });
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
                trim: design,
                metal,
                signals,
            };
            if current.params != next
                && let Some(mut material) = assets.get_mut(handle)
            {
                material.params = next;
            }
        } else {
            let handle = assets.add(PaletteMaterial {
                engraving: atlas.0.clone(),
                params: PaletteParams {
                    trim: design,
                    metal,
                    signals: target,
                },
            });
            commands.entity(entity).insert(MaterialNode(handle));
        }
    }
}

pub(crate) fn install(app: &mut App) {
    const FILE: &str = "../../../../art/baylee/ranks/table.png";
    app.init_resource::<Standings>();
    if app.get_sub_app(bevy::render::RenderApp).is_none() {
        return;
    }
    embedded_asset!(app, "table_palette.wesl");
    app.world()
        .resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>()
        .insert_asset(
            bevy::asset::io::embedded::watched_path(file!(), FILE),
            std::path::Path::new("baylee_client_table/ranks/table.png"),
            include_bytes!("../../../../art/baylee/ranks/table.png"),
        );
    let image = app
        .world()
        .resource::<AssetServer>()
        .load("embedded://baylee_client_table/ranks/table.png");
    app.insert_resource(Engravings(image));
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
    fn atlas_order_matches_the_exporter_including_all_placements() {
        let mut tiles = Vec::new();
        for style in &super::super::catalog::STYLES[..11] {
            for step in 0..=style.divisions {
                let division = (step > 0).then_some(style.divisions + 1 - step);
                let frame = RankArt::frame(style.english, division, None);
                let deck = RankArt::deck_frame(style.english, division, None);
                assert_eq!(trim(frame), trim(deck));
                tiles.push(trim(frame).x);
            }
        }
        for place in [3, 2, 1] {
            tiles.push(trim(RankArt::frame("champion", None, Some(place))).x);
        }
        assert_eq!(tiles, (1..=38u8).map(f32::from).collect::<Vec<_>>());
        assert_eq!(trim(RankArt::frame("unranked", None, None)), Vec4::ZERO);
    }

    #[test]
    fn strip_only_the_final_account_discriminator() {
        assert_eq!(
            name_parts("Du (Ada#c0de)"),
            ("Du (Ada)".into(), Some("#c0de".into()))
        );
        assert_eq!(
            name_parts("A#B#0123abcd"),
            ("A#B".into(), Some("#0123abcd".into()))
        );
        for plain in ["Name", "Name#red", "Name#test", "Name#123456789"] {
            assert_eq!(name_parts(plain), (plain.into(), None));
        }
    }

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
