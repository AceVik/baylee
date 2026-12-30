//! Borderless 3:2 Fantasy Winter Sanctum calendar mosaic, embedded painterly
//! backdrop, ambient snow & golden magic motes, carved dark-oak & wrought-brass
//! hinged doors, and unmistakable opened-door doorways.
use super::{
    Action, Book, Screen, api,
    draw::{ORDER, inline_icon_size, label, row_line_height},
};
use crate::{
    shellkit::{Frame, controls::Kit, focus::Stop, px_fixed, surfaces, tokens::dusk as tokens},
    ui_button::UiButton,
};
use baylee_client_core::Phrase;
use bevy::{
    asset::embedded_asset,
    input_focus::{InputFocus, InputFocusVisible},
    picking::hover::Hovered,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    text::LineHeight,
    ui::{Pressed, UiTransform, Val2, widget::NodeImageMode},
    window::{CursorIcon, PrimaryWindow, SystemCursorIcon},
};

pub(super) const CALENDAR_BORDER: f32 = 1.0;
pub(super) const CALENDAR_OUTER_RADIUS: f32 = tokens::RADIUS_PANEL;
pub(super) const DOOR_OUTER_RADIUS: f32 = 8.0;
pub(super) const PLAQUE_BORDER: f32 = 1.0;
pub(super) const PLAQUE_OUTER_RADIUS: f32 = 9.0;

#[must_use]
pub(super) fn inner_radius(outer: f32, border: f32) -> f32 {
    (outer - border).max(0.0)
}

#[derive(Component)]
pub(super) struct ButtonGlow;

/// Marker on the 3:2 calendar mosaic container so `attach_ambience` binds the
/// ambient falling-snow & golden magic-mote shader cleanly over the painting.
#[derive(Component)]
pub(super) struct BackdropAmbience;

/// Embedded default painterly Fantasy Winter Sanctum 3:2 backdrop used whenever
/// Central does not supply a custom hero artwork (and in offline `dev-control`).
#[derive(Resource, Clone)]
pub(super) struct DefaultBackdrop(pub(super) Handle<Image>);

impl DefaultBackdrop {
    fn load(assets: &AssetServer) -> Self {
        Self(assets.load("embedded://baylee_client/lobby/advent/winter_sanctum.jpg"))
    }
}

pub(super) fn plaque(commands: &mut Commands, kit: Kit) -> Entity {
    let mut access = accesskit::Node::new(accesskit::Role::Button);
    access.set_label(Phrase::AdventCalendar.text(kit.lang()));
    let small_nom = surfaces::whole_pixels(kit.m.small);
    let head_nom = surfaces::whole_pixels(kit.m.head);
    let button = commands
        .spawn((
            Action::Open,
            Stop::new(super::super::orders::PLAY.name, "advent"),
            bevy::a11y::AccessibilityNode(access),
            Name::new("Winter tavern calendar"),
            Node {
                width: percent(100),
                min_height: kit.m.px(70.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: kit.m.px(2.),
                padding: UiRect::axes(kit.m.px(56.), kit.m.px(6.)),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px_fixed(PLAQUE_OUTER_RADIUS)),
                border: UiRect::all(px_fixed(PLAQUE_BORDER)),
                ..default()
            },
            BorderColor::all(Color::srgb(0.84, 0.62, 0.28)),
            BackgroundColor(Color::srgb(0.085, 0.048, 0.026)),
        ))
        .id();
    let tavern = commands
        .spawn((
            Text::new(Phrase::AdventTavern.text(kit.lang())),
            crate::hud::tf(kit.fonts, small_nom),
            LineHeight::Px(row_line_height(small_nom)),
            TextColor(Color::srgb(0.95, 0.80, 0.54)),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    let event = commands
        .spawn((
            Text::new(Phrase::AdventName.text(kit.lang())),
            crate::hud::tf_bold(kit.fonts, head_nom),
            LineHeight::Px(row_line_height(head_nom)),
            TextColor(Color::srgb(1., 0.95, 0.82)),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(button).add_children(&[tavern, event]);
    button
}

#[derive(Component)]
struct Glow {
    button: Entity,
}

/// Child overlay holding `light.wesl` Mode 1 (drifting snow + warm golden motes)
/// over the Winter Sanctum painting inside the rounded calendar frame.
#[derive(Component)]
struct AmbienceSurface;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Light {
    #[uniform(0)]
    params: Vec4,
}
#[cfg(feature = "dev-control")]
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct ShaderProbe<'w, 's> {
    glows: Query<'w, 's, (&'static Glow, &'static MaterialNode<Light>)>,
    materials: Option<Res<'w, Assets<Light>>>,
}
#[cfg(feature = "dev-control")]
impl ShaderProbe<'_, '_> {
    pub(crate) fn button(&self, entity: Entity) -> Option<[f32; 4]> {
        let (_, node) = self.glows.iter().find(|(glow, _)| glow.button == entity)?;
        Some(self.materials.as_ref()?.get(node.id())?.params.to_array())
    }
}
impl UiMaterial for Light {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/advent/light.wesl".into()
    }
}

/// GPU uniform block driving `door.wesl`.
#[derive(Clone, Copy, PartialEq, Default, ShaderType)]
struct DoorUniform {
    /// x: time (s), y: hover (0..1), z: `open_progress` (0..1), w: motion (0/1)
    anim: Vec4,
    /// x: state (0=locked, 1=open, 2=solved, 3=claimed), y: special (0/1), z: press (0..1), w: seed
    flags: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct DoorMaterial {
    #[uniform(0)]
    uniform: DoorUniform,
}

impl UiMaterial for DoorMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/advent/door.wesl".into()
    }
}

/// Interactive state and eased animation channels for each door in the mosaic.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct DoorTile {
    pub(super) door: u8,
    pub(super) state: api::DoorState,
    pub(super) special: bool,
    pub(super) hover: f32,
    pub(super) press: f32,
    pub(super) open_progress: f32,
    pub(super) seed: f32,
    pub(super) plate: Option<Entity>,
}

/// Marker on the door number plate attached to a closed `Open` shutter so it
/// glides and folds cleanly with the swinging door leaf.
#[derive(Component)]
pub(super) struct DoorPlate;

/// Child quad holding the custom `DoorMaterial` shader for a [`DoorTile`].
#[derive(Component)]
struct DoorSurface {
    door: Entity,
}

/// Marker on the opened-door recessed interior container (`Solved`/`Claimed`).
#[derive(Component)]
pub(super) struct OpenedNiche {
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) door: u8,
}

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>()
        || app.get_sub_app(bevy::render::RenderApp).is_none()
    {
        return;
    }
    bevy::shader::load_shader_library!(app, "common.wesl");
    embedded_asset!(app, "light.wesl");
    embedded_asset!(app, "door.wesl");
    embedded_asset!(app, "winter_sanctum.jpg");
    let backdrop = DefaultBackdrop::load(app.world().resource());
    if crate::quality::MOBILE {
        // A phone has no memory for it while a game is played.
        app.add_systems(
            OnEnter(crate::DuelPhase::Playing),
            |mut art: ResMut<DefaultBackdrop>| art.0 = Handle::default(),
        )
        .add_systems(
            OnExit(crate::DuelPhase::Playing),
            |mut art: ResMut<DefaultBackdrop>, assets: Res<AssetServer>| {
                *art = DefaultBackdrop::load(&assets);
            },
        );
    }
    app.insert_resource(backdrop)
        .add_plugins((
            UiMaterialPlugin::<Light>::default(),
            UiMaterialPlugin::<DoorMaterial>::default(),
        ))
        .add_systems(
            Update,
            (
                attach,
                attach_ambience,
                animate,
                attach_doors,
                sync_door_materials,
            )
                .chain()
                .after(super::DrawSet),
        );
}

fn door_state_code(state: api::DoorState) -> f32 {
    match state {
        api::DoorState::Locked | api::DoorState::Expired => 0.0,
        api::DoorState::Open => 1.0,
        api::DoorState::Solved => 2.0,
        api::DoorState::Claimed => 3.0,
    }
}

fn door_uniform(tile: &DoorTile, time: f32, motion: bool) -> DoorUniform {
    let t = if motion { time.rem_euclid(120.0) } else { 0.0 };
    DoorUniform {
        anim: Vec4::new(t, tile.hover, tile.open_progress, f32::from(motion)),
        flags: Vec4::new(
            door_state_code(tile.state),
            f32::from(tile.special),
            tile.press,
            tile.seed,
        ),
    }
}

fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

/// Advances an active hinged door-opening animation and launches the real
/// engine puzzle table once the sequence completes.
pub(super) fn advance_opening(
    mut book: ResMut<Book>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut advent_cmds: MessageWriter<crate::advent_duel::AdventCommand>,
) {
    let Some(mut op) = book.opening else {
        return;
    };
    if book.screen != Screen::Calendar {
        book.bypass_change_detection().opening = None;
        return;
    }
    let reduce_motion = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    if reduce_motion {
        op.elapsed = op.duration;
    } else {
        op.elapsed += time.delta_secs().min(0.05);
    }
    if op.elapsed >= op.duration {
        let year = if book.year() > 0 { book.year() } else { 2026 };
        book.bypass_change_detection().opening = None;
        advent_cmds.write(crate::advent_duel::AdventCommand::Launch {
            year,
            door: op.door,
            already_claimed: op.replay,
        });
    } else {
        book.bypass_change_detection().opening = Some(op);
    }
}

/// Eases hover lift, focus glow, press feedback, opening door-plate fold,
/// golden shadow halos, and pointer cursor icon for all doors in the mosaic.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn animate_doors(
    mut commands: Commands,
    book: Res<Book>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    focus: Option<Res<InputFocus>>,
    focus_visible: Option<Res<InputFocusVisible>>,
    mut cursor_owner: Local<bool>,
    windows: Query<Entity, With<PrimaryWindow>>,
    mut doors: Query<(
        Entity,
        &mut DoorTile,
        Option<&Hovered>,
        Has<Pressed>,
        &mut UiTransform,
        &mut BoxShadow,
        &mut ZIndex,
    )>,
    mut plates: Query<(&mut UiTransform, &mut Visibility), (With<DoorPlate>, Without<DoorTile>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let reduce_motion = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    let focused_entity = focus_visible
        .as_deref()
        .is_some_and(|v| v.0)
        .then(|| focus.as_deref().and_then(InputFocus::get))
        .flatten();
    let mut any_hovered = false;

    for (entity, mut tile, hovered, pressed, mut transform, mut shadow, mut z) in &mut doors {
        let active = matches!(
            tile.state,
            api::DoorState::Open | api::DoorState::Solved | api::DoorState::Claimed
        );
        let is_hovered = active && hovered.is_some_and(|h| h.0);
        any_hovered |= is_hovered;
        let is_focused = active && focused_entity == Some(entity);
        let open_progress = book
            .opening
            .filter(|op| op.door == tile.door)
            .map_or(0.0, super::OpeningDoor::progress);
        let is_opening = open_progress > 0.0 || book.opening.is_some_and(|op| op.door == tile.door);

        let target_hover = if active && (is_hovered || is_focused || is_opening) {
            1.0
        } else {
            0.0
        };
        let target_press = if active && pressed && !is_opening {
            1.0
        } else {
            0.0
        };

        if reduce_motion {
            tile.hover = target_hover;
            tile.press = target_press;
        } else {
            let hover_rate = if target_hover > tile.hover { 14.0 } else { 9.0 };
            let alpha = 1.0 - (-hover_rate * dt).exp();
            tile.hover += (target_hover - tile.hover) * alpha;
            if (tile.hover - target_hover).abs() < 0.002 {
                tile.hover = target_hover;
            }
            let press_alpha = 1.0 - (-22.0 * dt).exp();
            tile.press += (target_press - tile.press) * press_alpha;
            if (tile.press - target_press).abs() < 0.002 {
                tile.press = target_press;
            }
        }
        tile.open_progress = open_progress;

        sync_door_transform(
            &tile,
            active,
            reduce_motion,
            is_opening,
            &mut transform,
            &mut z,
        );
        sync_door_halo(&tile, active, &mut shadow);
        if tile.state == api::DoorState::Open
            && let Some(plate_entity) = tile.plate
            && let Ok((mut plate_tf, mut plate_vis)) = plates.get_mut(plate_entity)
        {
            sync_door_plate(&tile, reduce_motion, &mut plate_tf, &mut plate_vis);
        }
    }

    // Crisp desktop pointer hand feedback while hovering an interactive calendar door.
    let show_pointer = book.screen == Screen::Calendar && any_hovered;
    if show_pointer != *cursor_owner {
        if let Some(window) = windows.iter().next() {
            let icon = if show_pointer {
                SystemCursorIcon::Pointer
            } else {
                SystemCursorIcon::Default
            };
            commands.entity(window).insert(CursorIcon::System(icon));
            *cursor_owner = show_pointer;
        } else if !show_pointer {
            *cursor_owner = false;
        }
    }
}

fn sync_door_transform(
    tile: &DoorTile,
    active: bool,
    reduce_motion: bool,
    is_opening: bool,
    transform: &mut UiTransform,
    z_index: &mut ZIndex,
) {
    let (scale, lift_y) = if !active || reduce_motion {
        (1.0, 0.0)
    } else {
        let hover_t = smoothstep(tile.hover);
        let open_t = ease_out_cubic(tile.open_progress);
        let hover_scale = if tile.state == api::DoorState::Open {
            0.045
        } else {
            0.030
        };
        let next_scale = 1.0 + hover_t * hover_scale + open_t * 0.040 - tile.press * 0.015;
        let next_y = -(hover_t * 2.5 + open_t * 2.5) + tile.press * 1.2;
        (next_scale, next_y)
    };
    let target_tf = UiTransform {
        scale: Vec2::splat(scale),
        translation: Val2::px(0.0, lift_y),
        ..default()
    };
    if (transform.scale - target_tf.scale).length_squared() > 1e-6
        || transform.translation != target_tf.translation
    {
        *transform = target_tf;
    }
    let desired_z = if is_opening {
        ZIndex(14)
    } else if tile.hover > 0.06 {
        ZIndex(8)
    } else {
        ZIndex(2)
    };
    if *z_index != desired_z {
        *z_index = desired_z;
    }
}

fn sync_door_halo(tile: &DoorTile, active: bool, shadow: &mut BoxShadow) {
    if !active {
        if !shadow.0.is_empty() {
            shadow.0.clear();
        }
        return;
    }
    let o = ease_out_cubic(tile.open_progress);
    let h = smoothstep(tile.hover);
    let base_alpha = match tile.state {
        api::DoorState::Open if tile.special => 0.34,
        api::DoorState::Open => 0.22,
        api::DoorState::Solved => 0.30,
        api::DoorState::Claimed => 0.16,
        _ => 0.0,
    };
    let glow_alpha = (base_alpha + h * 0.44 + o * 0.56).clamp(0.0, 0.96);
    let halo_color = if o > 0.05 {
        Color::srgba(1.0, 0.86, 0.46, glow_alpha)
    } else if tile.state == api::DoorState::Open {
        Color::srgba(0.98, 0.72, 0.28, glow_alpha)
    } else {
        Color::srgba(0.94, 0.64, 0.22, glow_alpha)
    };
    let next_shadow = ShadowStyle {
        color: halo_color,
        x_offset: px_fixed(0.0),
        y_offset: px_fixed(if o > 0.05 { 0.0 } else { 2.0 }),
        spread_radius: px_fixed(0.5 + h * 1.5 + o * 5.0),
        blur_radius: px_fixed(10.0 + h * 13.0 + o * 24.0),
    };
    if shadow.0.len() != 1 || shadow.0[0] != next_shadow {
        shadow.0 = vec![next_shadow];
    }
}

fn sync_door_plate(
    tile: &DoorTile,
    reduce_motion: bool,
    plate_tf: &mut UiTransform,
    plate_vis: &mut Visibility,
) {
    if tile.open_progress >= 0.24 {
        if *plate_vis != Visibility::Hidden {
            *plate_vis = Visibility::Hidden;
        }
        return;
    }
    if *plate_vis != Visibility::Inherited {
        *plate_vis = Visibility::Inherited;
    }
    let (sx, tx) = if reduce_motion {
        (1.0, 0.0)
    } else if tile.open_progress > 0.0 {
        let f = ease_out_cubic((tile.open_progress / 0.24).clamp(0.0, 1.0));
        ((1.0 - f * 0.32).max(0.68), -18.0 * f)
    } else {
        let h = smoothstep(tile.hover);
        (1.0 - h * 0.06, -4.5 * h)
    };
    let next_tf = UiTransform {
        scale: Vec2::new(sx, 1.0),
        translation: Val2::percent(tx, 0.0),
        ..default()
    };
    if (plate_tf.scale - next_tf.scale).length_squared() > 1e-6
        || plate_tf.translation != next_tf.translation
    {
        *plate_tf = next_tf;
    }
}

fn attach_doors(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut doors: Query<(Entity, &DoorTile, &mut BackgroundColor), Added<DoorTile>>,
    mut assets: ResMut<Assets<DoorMaterial>>,
) {
    let motion = prefs.as_deref().is_none_or(|p| !p.all().reduce_motion);
    let now = time.elapsed_secs();
    for (door, tile, mut bg) in &mut doors {
        let surface = commands
            .spawn((
                DoorSurface { door },
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    right: px_fixed(0.0),
                    top: px_fixed(0.0),
                    bottom: px_fixed(0.0),
                    border_radius: BorderRadius::all(px_fixed(DOOR_OUTER_RADIUS)),
                    ..default()
                },
                MaterialNode(assets.add(DoorMaterial {
                    uniform: door_uniform(tile, now, motion),
                })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(door).insert_child(0, surface);
        bg.0 = Color::NONE;
    }
}

fn sync_door_materials(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    doors: Query<&DoorTile>,
    surfaces: Query<(&DoorSurface, &MaterialNode<DoorMaterial>)>,
    mut assets: ResMut<Assets<DoorMaterial>>,
) {
    let motion = prefs.as_deref().is_none_or(|p| !p.all().reduce_motion);
    let now = time.elapsed_secs();
    for (surface, material) in &surfaces {
        let Ok(tile) = doors.get(surface.door) else {
            continue;
        };
        let next = door_uniform(tile, now, motion);
        if assets.get(material.id()).is_some_and(|m| m.uniform != next)
            && let Some(mut m) = assets.get_mut(material.id())
        {
            m.uniform = next;
        }
    }
}

/// The plaque's one light, kept across the lobby's rebuilds: a fresh material
/// per rebuilt plaque started dark and unprepared, so the plaque blinked on
/// every press anywhere in the lobby (owner, 02.12.2026: "flackert bei jedem
/// Klick"). Its hover and glow are eased in `animate`, so a rebuilt button
/// takes up the light where the last one left it.
#[derive(Resource)]
struct PlaqueLight(Handle<Light>);

fn attach(
    mut commands: Commands,
    buttons: Query<Entity, Added<ButtonGlow>>,
    mut assets: ResMut<Assets<Light>>,
    light: Option<Res<PlaqueLight>>,
) {
    let inner_r = inner_radius(PLAQUE_OUTER_RADIUS, PLAQUE_BORDER);
    let light = match light {
        Some(light) => light.0.clone(),
        None if buttons.is_empty() => return,
        None => {
            let handle = assets.add(Light { params: Vec4::ZERO });
            commands.insert_resource(PlaqueLight(handle.clone()));
            handle
        }
    };
    for button in &buttons {
        let e = commands
            .spawn((
                Glow { button },
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    right: px_fixed(0.0),
                    top: px_fixed(0.0),
                    bottom: px_fixed(0.0),
                    border_radius: BorderRadius::all(px_fixed(inner_r)),
                    ..default()
                },
                MaterialNode(light.clone()),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(button).insert_child(0, e);
    }
}

fn attach_ambience(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mosaics: Query<(Entity, &Node), Added<BackdropAmbience>>,
    mut assets: ResMut<Assets<Light>>,
) {
    let motion = prefs.as_deref().is_none_or(|p| !p.all().reduce_motion);
    let now = if motion {
        time.elapsed_secs().rem_euclid(120.0)
    } else {
        0.0
    };
    for (mosaic, node) in &mosaics {
        let surface = commands
            .spawn((
                AmbienceSurface,
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    right: px_fixed(0.0),
                    top: px_fixed(0.0),
                    bottom: px_fixed(0.0),
                    border_radius: node.border_radius,
                    ..default()
                },
                ZIndex(1),
                MaterialNode(assets.add(Light {
                    params: Vec4::new(now, f32::from(motion), 0.0, 2.0),
                })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(mosaic).insert_child(0, surface);
    }
}

fn animate(
    book: Res<Book>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    interactions: Query<(Ref<Hovered>, Has<Pressed>)>,
    glows: Query<(&Glow, &MaterialNode<Light>)>,
    ambiences: Query<&MaterialNode<Light>, With<AmbienceSurface>>,
    mut assets: ResMut<Assets<Light>>,
) {
    let allow_motion = prefs.as_deref().is_none_or(|p| !p.all().reduce_motion);
    let plaque_motion = book.unsolved() && allow_motion;
    // About a tenth of a second to settle; no easing without motion.
    let ease = if allow_motion {
        1.0 - (-time.delta_secs() * 24.0).exp()
    } else {
        1.0
    };
    for (g, material) in &glows {
        let Some(was) = assets.get(material.id()).map(|m| m.params) else {
            continue;
        };
        let hover = match interactions.get(g.button) {
            // A button the rebuild just stood up has not been hit-tested
            // yet: it keeps the light where the last one left it.
            Ok((h, _)) if h.is_added() => was.z,
            Ok((_, true)) => 1.,
            Ok((h, false)) if h.0 => 0.55,
            _ => 0.,
        };
        let t = if plaque_motion {
            time.elapsed_secs().rem_euclid(48.)
        } else {
            0.
        };
        let toward = |from: f32, to: f32| {
            if (to - from).abs() < 0.002 {
                to
            } else {
                from + (to - from) * ease
            }
        };
        let params = Vec4::new(
            t,
            toward(was.y, f32::from(plaque_motion)),
            toward(was.z, hover),
            toward(was.w, f32::from(book.unsolved())),
        );
        if was != params
            && let Some(mut m) = assets.get_mut(material.id())
        {
            m.params = params;
        }
    }

    let amb_t = if allow_motion {
        time.elapsed_secs().rem_euclid(120.0)
    } else {
        0.0
    };
    let opening_boost = book.opening.map_or(0.0, super::OpeningDoor::progress);
    let amb_params = Vec4::new(amb_t, f32::from(allow_motion), opening_boost, 2.0);
    for material in &ambiences {
        if assets
            .get(material.id())
            .is_some_and(|m| m.params != amb_params)
            && let Some(mut m) = assets.get_mut(material.id())
        {
            m.params = amb_params;
        }
    }
}

#[derive(Clone, Copy)]
struct Place {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
const NUMBERS: [u8; 23] = [
    17, 3, 21, 8, 14, 1, 10, 19, 5, 23, 6, 15, 2, 12, 22, 4, 20, 9, 7, 18, 11, 13, 16,
];
fn place(index: usize) -> Place {
    match index {
        0..6 => Place {
            x: 2. + 16.3 * index as f32,
            y: 4.,
            w: 14.,
            h: 14.,
        },
        6..18 => {
            let slot = index - 6;
            Place {
                x: [3., 21., 63., 81.][slot % 4],
                y: 25. + 18. * (slot / 4) as f32,
                w: 14.,
                h: 14.,
            }
        }
        18..23 => Place {
            x: 3. + 19.8 * (index - 18) as f32,
            y: 82.,
            w: 15.,
            h: 14.,
        },
        _ => Place {
            x: 42.,
            y: 34.,
            w: 16.,
            h: 40.,
        },
    }
}

pub(super) fn mosaic(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    book: &Book,
    default_backdrop: Option<&DefaultBackdrop>,
) {
    let Some(c) = &book.calendar else { return };
    let inner_r = if kit.m.frame == Frame::Phone {
        0.0
    } else {
        inner_radius(CALENDAR_OUTER_RADIUS, CALENDAR_BORDER)
    };
    let mosaic = commands
        .spawn((
            BackdropAmbience,
            Node {
                width: percent(100),
                height: percent(100),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px_fixed(inner_r)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.06, 0.036, 0.022)),
            Name::new("Advent winter tavern"),
        ))
        .id();
    commands.entity(parent).add_child(mosaic);
    let hero_image = c
        .hero
        .as_ref()
        .and_then(|meta| book.scoped_image(&api::AssetScope::Calendar { year: c.year }, meta))
        .or_else(|| default_backdrop.map(|backdrop| &backdrop.0));
    if let Some(image) = hero_image {
        commands.entity(mosaic).insert(ImageNode {
            image: image.clone(),
            image_mode: NodeImageMode::Stretch,
            ..default()
        });
    }
    for (i, n) in NUMBERS.into_iter().chain([24]).enumerate() {
        let Some(door) = book.door(n) else { continue };
        let p = place(i);
        tile(commands, mosaic, kit, book, door, p);
    }
    let image_failed = c.hero.is_some()
        && book
            .media
            .error(api::AssetScope::Calendar { year: c.year })
            .is_some();
    if image_failed || book.error.is_some() {
        let message = if image_failed {
            Phrase::AdventImageFailed.text(kit.lang())
        } else {
            Phrase::AdventUnavailable.text(kit.lang())
        };
        floating_error_banner(commands, mosaic, kit, message);
    }
}

fn floating_error_banner(commands: &mut Commands, mosaic: Entity, kit: Kit, message: &str) {
    let strip = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                bottom: kit.m.px(12.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(22),
            Pickable::IGNORE,
        ))
        .id();
    let pill = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                padding: UiRect::axes(kit.m.px(14.0), kit.m.px(7.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.095, 0.056, 0.030, 0.95)),
            BorderColor::all(tokens::GOLD.with_alpha(0.62)),
        ))
        .id();
    label(commands, pill, kit, message, tokens::INK);
    super::draw::tile_action(
        commands,
        pill,
        kit,
        Phrase::AdventRetry.text(kit.lang()),
        Action::Retry,
        "retry",
        0,
    );
    commands.entity(strip).add_child(pill);
    commands.entity(mosaic).add_child(strip);
}

fn fallback_door_bg(state: api::DoorState) -> Color {
    match state {
        api::DoorState::Open => Color::srgba(0.11, 0.064, 0.032, 0.86),
        api::DoorState::Solved | api::DoorState::Claimed => Color::srgba(0.12, 0.058, 0.022, 0.92),
        api::DoorState::Locked | api::DoorState::Expired => Color::srgba(0.065, 0.038, 0.022, 0.28),
    }
}

fn tile(
    commands: &mut Commands,
    mosaic: Entity,
    kit: Kit,
    book: &Book,
    door: &api::Door,
    p: Place,
) {
    let n = door.door;
    let active = matches!(
        door.state,
        api::DoorState::Open | api::DoorState::Solved | api::DoorState::Claimed
    );
    let opened = matches!(door.state, api::DoorState::Solved | api::DoorState::Claimed);
    let special = matches!(n, 6 | 13 | 20 | 24);
    let name = format!(
        "{} · {}",
        Phrase::AdventDoor.fill(kit.lang(), &[&n.to_string()]),
        state_label(door.state).text(kit.lang())
    );
    let mut access = accesskit::Node::new(if active {
        accesskit::Role::Button
    } else {
        accesskit::Role::Label
    });
    access.set_label(name.clone());

    let e = commands
        .spawn((
            Name::new(name),
            bevy::a11y::AccessibilityNode(access),
            Node {
                position_type: PositionType::Absolute,
                left: percent(p.x),
                top: percent(p.y),
                width: percent(p.w),
                height: percent(p.h),
                border_radius: BorderRadius::all(px_fixed(DOOR_OUTER_RADIUS)),
                overflow: Overflow::clip(),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(fallback_door_bg(door.state)),
            UiTransform::default(),
            BoxShadow::default(),
            ZIndex(2),
        ))
        .id();

    let plate = if opened {
        let niche = opened_niche(commands, kit, book, door, special);
        commands.entity(e).add_child(niche);
        None
    } else {
        let p_entity = closed_number_plate(commands, kit, door, special);
        commands.entity(e).add_child(p_entity);
        Some(p_entity)
    };

    commands.entity(e).insert(DoorTile {
        door: n,
        state: door.state,
        special,
        hover: 0.0,
        press: 0.0,
        open_progress: book
            .opening
            .filter(|op| op.door == n)
            .map_or(0.0, super::OpeningDoor::progress),
        seed: f32::from(n) * 0.713,
        plate,
    });

    if active {
        commands
            .entity(e)
            .insert((UiButton, Action::Door(n), Stop::item(ORDER.name, "door", n)));
    }
    commands.entity(mosaic).add_child(e);
}

fn closed_number_plate(
    commands: &mut Commands,
    kit: Kit,
    door: &api::Door,
    special: bool,
) -> Entity {
    let n = door.door;
    let is_open = door.state == api::DoorState::Open;
    let nominal = surfaces::whole_pixels(if n == 24 { kit.m.head } else { kit.m.text });
    let line_h = row_line_height(nominal);
    let plate = commands
        .spawn((
            DoorPlate,
            UiTransform::default(),
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                column_gap: kit.m.px(4.5),
                padding: UiRect::axes(kit.m.px(7.5), kit.m.px(2.5)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(if is_open {
                if special {
                    Color::srgba(0.16, 0.068, 0.032, 0.94)
                } else {
                    Color::srgba(0.11, 0.062, 0.032, 0.94)
                }
            } else {
                Color::srgba(0.072, 0.044, 0.026, 0.80)
            }),
            BorderColor::all(if is_open {
                if special {
                    tokens::GOLD.with_alpha(0.92)
                } else {
                    tokens::GOLD.with_alpha(0.74)
                }
            } else if special {
                Color::srgba(0.78, 0.56, 0.24, 0.46)
            } else {
                Color::srgba(0.62, 0.46, 0.24, 0.30)
            }),
            Pickable::IGNORE,
        ))
        .id();
    let text = commands
        .spawn((
            Text::new(n.to_string()),
            crate::hud::tf_bold(kit.fonts, nominal),
            LineHeight::Px(line_h),
            TextColor(if special {
                tokens::GOLD
            } else if is_open {
                Color::srgb(1.0, 0.95, 0.84)
            } else {
                Color::srgba(0.94, 0.88, 0.78, 0.86)
            }),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plate).add_child(text);
    if is_open {
        let icon = commands
            .spawn((
                Text::new(crate::lobby::parts::STAR.to_string()),
                crate::hud::icon_tf(kit.fonts, inline_icon_size(nominal)),
                LineHeight::Px(line_h),
                TextColor(tokens::GOLD),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(plate).add_child(icon);
    }
    plate
}

/// Visual contents inside an already-opened (`Solved` / `Claimed`) door tile:
/// shifted right of the folded left wooden shutter so the reward crest, check
/// mark, and door number sit neatly inside the recessed illuminated doorway.
fn opened_niche(
    commands: &mut Commands,
    kit: Kit,
    book: &Book,
    door: &api::Door,
    special: bool,
) -> Entity {
    let n = door.door;
    let is_solved = door.state == api::DoorState::Solved;
    let reward_glyph = if is_solved {
        '\u{f06b}'
    } else if let Some(item) = book.door_reward(n) {
        super::draw::kind_glyph(item.kind)
    } else {
        crate::lobby::parts::STAR
    };
    let niche = commands
        .spawn((
            OpenedNiche { door: n },
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: kit.m.px(if n == 24 { 8.0 } else { 3.5 }),
                padding: UiRect {
                    left: percent(22.0),
                    right: percent(6.0),
                    top: percent(6.0),
                    bottom: percent(6.0),
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let crest = opened_crest(commands, kit, n, reward_glyph, is_solved, special);
    let num_pill = opened_number_pill(commands, kit, n, special);
    commands.entity(niche).add_children(&[crest, num_pill]);
    niche
}

fn opened_crest(
    commands: &mut Commands,
    kit: Kit,
    n: u8,
    reward_glyph: char,
    is_solved: bool,
    special: bool,
) -> Entity {
    let nominal = surfaces::whole_pixels(if n == 24 { kit.m.head } else { kit.m.small });
    let icon_px = inline_icon_size(nominal);
    let line_h = row_line_height(nominal);
    let crest = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: kit.m.px(4.5),
                padding: UiRect::axes(
                    kit.m.px(if n == 24 { 10.0 } else { 7.0 }),
                    kit.m.px(if n == 24 { 4.0 } else { 2.5 }),
                ),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.13, 0.072, 0.028, 0.88)),
            BorderColor::all(if is_solved || special {
                tokens::GOLD.with_alpha(0.90)
            } else {
                tokens::GOLD.with_alpha(0.66)
            }),
            Pickable::IGNORE,
        ))
        .id();
    let reward_icon = commands
        .spawn((
            Text::new(reward_glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, icon_px),
            LineHeight::Px(line_h),
            TextColor(tokens::GOLD),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let check_icon = commands
        .spawn((
            Text::new(crate::hud::glyph::CHECK.to_string()),
            crate::hud::icon_tf(kit.fonts, (icon_px * 0.90).round()),
            LineHeight::Px(line_h),
            TextColor(if special || is_solved {
                Color::srgb(1.0, 0.90, 0.56)
            } else {
                Color::srgb(0.46, 0.92, 0.68)
            }),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(crest)
        .add_children(&[reward_icon, check_icon]);
    crest
}

fn opened_number_pill(commands: &mut Commands, kit: Kit, n: u8, special: bool) -> Entity {
    let nominal = surfaces::whole_pixels(if n == 24 { kit.m.text } else { kit.m.small });
    let line_h = row_line_height(nominal);
    let num_pill = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(kit.m.px(6.5), kit.m.px(1.5)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.046, 0.022, 0.82)),
            BorderColor::all(Color::srgba(0.80, 0.58, 0.24, 0.44)),
            Pickable::IGNORE,
        ))
        .id();
    let num_text = commands
        .spawn((
            Text::new(n.to_string()),
            crate::hud::tf_bold(kit.fonts, nominal),
            LineHeight::Px(line_h),
            TextColor(if special {
                tokens::GOLD
            } else {
                Color::srgb(0.98, 0.92, 0.78)
            }),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(num_pill).add_child(num_text);
    num_pill
}

fn state_label(state: api::DoorState) -> Phrase {
    match state {
        api::DoorState::Locked => Phrase::AdventLocked,
        api::DoorState::Open => Phrase::AdventAvailable,
        api::DoorState::Solved => Phrase::AdventSolved,
        api::DoorState::Claimed => Phrase::AdventClaimed,
        api::DoorState::Expired => Phrase::AdventExpired,
    }
}

#[cfg(test)]
mod tests {
    use super::{CALENDAR_BORDER, CALENDAR_OUTER_RADIUS, NUMBERS, inner_radius, place};

    #[test]
    fn the_advent_door_shader_accepts_the_native_ui_vertex_input() {
        let prelude = "struct UiVertexOutput { @location(0) uv: vec2<f32>, @location(1) border_widths: vec4<f32>, @location(2) border_radius_x: vec4<f32>, @location(3) border_radius_y: vec4<f32>, @location(4) @interpolate(flat) size: vec2<f32>, @builtin(position) position: vec4<f32> };";
        let libraries = [
            ("bevy_ui_render/ui_vertex_output.wesl", prelude),
            (
                "baylee_client/lobby/advent/common.wesl",
                include_str!("common.wesl"),
            ),
        ];
        for (name, body) in [
            ("light", include_str!("light.wesl")),
            ("door", include_str!("door.wesl")),
        ] {
            crate::cardmat::testing::check_wesl(
                &libraries,
                &format!("baylee_client/lobby/advent/{name}.wesl"),
                body,
            );
        }
    }

    #[test]
    fn door_shader_uses_no_fract_sin_hash() {
        for (name, src) in [
            ("door.wesl", include_str!("door.wesl")),
            ("light.wesl", include_str!("light.wesl")),
            ("common.wesl", include_str!("common.wesl")),
        ] {
            assert!(
                !src.contains("fract(sin("),
                "{name} must not use fract(sin(...)) hashing"
            );
        }
    }

    #[test]
    fn inner_radius_is_concentric_and_clamped_at_zero() {
        assert!(
            (inner_radius(CALENDAR_OUTER_RADIUS, CALENDAR_BORDER)
                - (CALENDAR_OUTER_RADIUS - CALENDAR_BORDER).max(0.0))
            .abs()
                < f32::EPSILON
        );
        assert!(inner_radius(0.0, 2.0).abs() < f32::EPSILON);
        assert!((inner_radius(8.0, 5.0) - 3.0).abs() < f32::EPSILON);
    }

    #[test]
    fn twenty_four_doors_are_unique_inside_the_same_image_without_overlap() {
        let mut ids = NUMBERS.to_vec();
        ids.push(24);
        ids.sort_unstable();
        assert_eq!(ids, (1..=24).collect::<Vec<_>>());
        for i in 0..24 {
            let a = place(i);
            assert!(a.x >= 0. && a.y >= 0. && a.x + a.w <= 100. && a.y + a.h <= 100.);
            for j in 0..i {
                let b = place(j);
                assert!(
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y
                );
            }
        }
    }
}
