//! Ranked surface and portrait treatment for the two in-game seat palettes.
use super::RankArt;
mod tiles;
use crate::ambience::{ClickPulse, Feel};
use baylee_client_kit::fonts::mark_size;
use baylee_core::ids::PlayerId;
use bevy::{
    asset::embedded_asset,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
#[cfg(feature = "dev-control")]
pub use tiles::SampleGlint;
pub use tiles::{LineupTrim, SeatFrame};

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
    let Some(art) = art.filter(|art| art.is_placed()) else {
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
    /// Keep the jewel colour separate from the live plate's input channels.
    gem: Vec4,
    /// Turn (lineup plates use the free rail height), priority, motion and surface mode.
    signals: Vec4,
    /// Pointer warmth, press energy, selected target and keyboard aim.
    interaction: Vec4,
}

/// Credited art crops under the inset deck frame. The same image occupies
/// both slots on a single-commander cover.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct CoverArt {
    /// Front art of a commander or the published cover.
    #[texture(0)]
    #[sampler(1)]
    pub first: Handle<Image>,
    /// Second commander.
    #[texture(2)]
    pub second: Handle<Image>,
    /// Whether to divide the ground between partners.
    #[uniform(3)]
    pub split: f32,
}

impl UiMaterial for CoverArt {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/rank_art/cover_art.wesl".into()
    }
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
            // The kit takes hover/press from the parent of an ignored face.
            // Only the engraved material paints the effect. The hit box and
            // the text, including a rotated plate, stay exactly in place.
            Feel::tinting_to(Color::NONE, Color::NONE),
            ClickPulse::subtle(Color::NONE, Color::NONE, Color::NONE),
            BackgroundColor(Color::NONE),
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
                    crate::hud::icon_tf(fonts, mark_size(fallback, size, 0.35)),
                    TextColor(crate::aibadge::portrait_ink(fallback)),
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

/// Leave the normal turn and priority channels independent of interaction.
fn interaction(
    duel: &crate::Duel,
    player: PlayerId,
    pointer: Option<(&Feel, &ClickPulse)>,
) -> Vec4 {
    use crate::hud::seatbar::attached::PlateLight;
    let Some((feel, pulse)) = pointer else {
        return Vec4::ZERO;
    };
    let state = PlateLight::of(duel, player, false);
    Vec4::new(
        feel.warmth.abs(),
        pulse.energy,
        if state == PlateLight::Chosen { 1. } else { 0. },
        if state == PlateLight::Aimed { 1. } else { 0. },
    )
}

#[allow(clippy::type_complexity)] // shared material for the detail, plate and roster
fn light_palettes(
    mut commands: Commands,
    atlas: Res<Engravings>,
    mut assets: ResMut<Assets<PaletteMaterial>>,
    surfaces: Query<(
        Entity,
        &PaletteSurface,
        Option<&MaterialNode<PaletteMaterial>>,
        Option<(&Feel, &ClickPulse)>,
    )>,
    standings: Res<Standings>,
    (duel, wait, prefs, time): (
        Res<crate::Duel>,
        Option<Res<crate::hud::WaitPace>>,
        Res<crate::prefs::Prefs>,
        Res<Time>,
    ),
    quality: Option<Res<crate::quality::InUse>>,
) {
    let still = prefs.all().reduce_motion;
    let motion = !crate::quality::ambient_still(still, quality.as_deref());
    let ease = if still {
        1.0
    } else {
        1.0 - (-6.5 * time.delta_secs()).exp()
    };
    for (entity, seat, material, pointer) in &surfaces {
        let feedback = interaction(&duel, seat.0, pointer);
        let view = duel.view.as_ref();
        let turn = view.is_some_and(|view| view.is_active(seat.0));
        let priority =
            view.is_some_and(|view| crate::hud::rail::shows_awaited(view, wait.as_deref(), seat.0));
        let target = Vec4::new(
            if turn { 1.0 } else { 0.0 },
            if priority { 1.0 } else { 0.0 },
            f32::from(motion),
            if seat.1 { 1.0 } else { 0.0 },
        );
        let colours = || {
            let art = standings.of(seat.0).player;
            let (metal, gem) = art.map_or((Vec4::new(0.16, 0.22, 0.32, 1.), Vec4::ZERO), |a| {
                let (metal, gem) = a.colours();
                (super::linear(metal), super::linear(gem))
            });
            (trim(art), metal, gem)
        };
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
            let mut interaction = feedback;
            // Warmth and pulse already follow the kit's motion preferences.
            // Ease only selection and keyboard focus, including cancellation.
            for axis in 2..4 {
                let delta = feedback[axis] - current.params.interaction[axis];
                if delta.abs() > 0.002 {
                    interaction[axis] = current.params.interaction[axis]
                        + delta * crate::hud::motion::exp_step(22., time.delta_secs(), still);
                }
            }
            let mut next = PaletteParams {
                signals,
                interaction,
                ..current.params
            };
            // A plate belongs to one seat for its whole lifetime. Only a
            // new public standing can change the engraving or jewel paint.
            if standings.is_changed() {
                (next.trim, next.metal, next.gem) = colours();
            }
            if current.params != next
                && let Some(mut material) = assets.get_mut(handle)
            {
                material.params = next;
            }
        } else {
            let (trim, metal, gem) = colours();
            let handle = assets.add(PaletteMaterial {
                engraving: atlas.0.clone(),
                params: PaletteParams {
                    trim,
                    metal,
                    gem,
                    signals: target,
                    interaction: feedback,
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
    embedded_asset!(app, "cover_art.wesl");
    app.add_plugins(UiMaterialPlugin::<CoverArt>::default());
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
    app.add_systems(
        PostUpdate,
        tiles::dress
            .in_set(super::Dress)
            .before(bevy::asset::AssetEventSystems)
            .before(bevy::ui::UiSystems::Prepare)
            .before(bevy::ui::UiSystems::Content)
            .before(bevy::ui::UiSystems::Layout)
            .before(bevy::ui::UiSystems::Stack),
    );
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

    #[test]
    fn a_late_player_rank_redresses_plate_and_roster_in_place_without_using_deck_elo() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::Duel>()
            .init_resource::<crate::prefs::Prefs>()
            .init_resource::<Standings>()
            .init_resource::<Assets<PaletteMaterial>>()
            .insert_resource(Engravings(Handle::default()))
            .add_systems(PostUpdate, light_palettes);
        let surfaces = [(55., 0.), (27., 10.)].map(|(height, inset)| {
            let world = app.world_mut();
            let plate = world.spawn(Node::default()).id();
            surface(
                &mut world.commands(),
                plate,
                PlayerId::new(0),
                height,
                inset,
            );
            world.flush();
            world.get::<Children>(plate).unwrap()[0]
        });
        let paints = |app: &App| {
            surfaces.map(|surface| {
                let world = app.world();
                let handle = world.get::<MaterialNode<PaletteMaterial>>(surface).unwrap();
                let material = world
                    .resource::<Assets<PaletteMaterial>>()
                    .get(handle)
                    .unwrap();
                (handle.0.id(), material.params)
            })
        };
        let tick = |app: &App| {
            app.world()
                .resource_ref::<Assets<PaletteMaterial>>()
                .last_changed()
        };
        app.world_mut().resource_mut::<Standings>().0[0].deck =
            RankArt::deck_frame("champion", None, Some(1));
        app.update();
        let first = paints(&app);
        assert!(first.iter().all(|(_, p)| p.trim == Vec4::ZERO));
        for art in [
            RankArt::frame("silver", Some(3), None),
            RankArt::frame("silver", Some(1), None),
            RankArt::frame("champion", None, Some(2)),
            None,
        ] {
            app.world_mut().resource_mut::<Standings>().0[0].player = art;
            app.update();
            for ((id, p), (initial, _)) in paints(&app).into_iter().zip(first) {
                assert_eq!(id, initial);
                assert_eq!(p.trim, trim(art));
                assert_eq!(
                    p.gem,
                    art.map_or(Vec4::ZERO, |a| super::super::linear(a.colours().1))
                );
                assert_eq!(p.interaction, Vec4::ZERO);
            }
            let before = tick(&app);
            app.update();
            assert_eq!(tick(&app), before, "the settled surface has no GPU upload");
        }
    }

    #[test]
    fn the_glass_responds_to_its_parent_without_moving_the_hit_area() {
        use bevy::picking::hover::PickingInteraction;
        use std::time::Duration;

        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::Duel>()
            .init_resource::<crate::prefs::Prefs>()
            .init_resource::<Standings>()
            .init_resource::<Assets<PaletteMaterial>>()
            .insert_resource(Engravings(Handle::default()))
            .add_systems(
                Update,
                (crate::ambience::feel, crate::ambience::click_pulse).chain(),
            )
            .add_systems(PostUpdate, light_palettes);
        let world = app.world_mut();
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        let plate = world
            .spawn((Node::default(), PickingInteraction::Hovered))
            .id();
        surface(&mut world.commands(), plate, PlayerId::new(0), 55., 0.);
        world.flush();
        let glass = world.get::<Children>(plate).unwrap()[0];
        let feedback = |app: &App| {
            let world = app.world();
            let handle = world.get::<MaterialNode<PaletteMaterial>>(glass).unwrap();
            let params = world
                .resource::<Assets<PaletteMaterial>>()
                .get(handle)
                .unwrap()
                .params;
            assert_eq!(world.get::<UiTransform>(glass).unwrap().scale, Vec2::ONE);
            assert_eq!(world.get::<UiTransform>(plate).unwrap().scale, Vec2::ONE);
            assert_eq!(params.signals.xy(), Vec2::ZERO);
            params.interaction
        };
        app.update();
        let hover = feedback(&app);
        assert!(hover.x > 0. && hover.x < 1.);
        app.world_mut()
            .entity_mut(plate)
            .insert(PickingInteraction::Pressed);
        app.update();
        assert!(feedback(&app).y >= 0.99);
        app.world_mut()
            .entity_mut(plate)
            .insert(PickingInteraction::None);
        app.update();
        let release = feedback(&app);
        assert!(release.y > 0. && release.y < 1.);
        for _ in 0..72 {
            app.update();
        }
        assert!(feedback(&app).abs_diff_eq(Vec4::ZERO, 0.001));
    }
}
