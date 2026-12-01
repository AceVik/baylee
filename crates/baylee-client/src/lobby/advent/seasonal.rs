//! Borderless 3:2 Winter Tavern calendar mosaic, interactive hinged doors,
//! hover/opening animations, and unmistakable opened-door doorways.
use super::{
    Action, Book, Screen, api,
    draw::{ORDER, label},
};
use crate::{
    shellkit::{controls::Kit, focus::Stop, px_fixed, tokens},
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
    ui::{Pressed, UiTransform, Val2},
    window::{CursorIcon, PrimaryWindow, SystemCursorIcon},
};

#[derive(Component)]
pub(super) struct ButtonGlow;

pub(super) fn plaque(commands: &mut Commands, kit: Kit) -> Entity {
    let mut access = accesskit::Node::new(accesskit::Role::Button);
    access.set_label(Phrase::AdventCalendar.text(kit.lang()));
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
                border_radius: BorderRadius::all(kit.m.px(9.)),
                border: UiRect::all(kit.m.px(1.)),
                ..default()
            },
            BorderColor::all(Color::srgb(0.77, 0.59, 0.32)),
            BackgroundColor(Color::srgb(0.033, 0.17, 0.18)),
        ))
        .id();
    let tavern = commands
        .spawn((
            Text::new(Phrase::AdventTavern.text(kit.lang())),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(Color::srgb(0.94, 0.79, 0.55)),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    let event = commands
        .spawn((
            Text::new(Phrase::AdventName.text(kit.lang())),
            crate::hud::tf_bold(kit.fonts, kit.m.head),
            TextColor(Color::srgb(1., 0.96, 0.84)),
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
    embedded_asset!(app, "light.wesl");
    embedded_asset!(app, "door.wesl");
    app.add_plugins((
        UiMaterialPlugin::<Light>::default(),
        UiMaterialPlugin::<DoorMaterial>::default(),
    ))
    .add_systems(
        Update,
        (attach, animate, attach_doors, sync_door_materials)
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
        api::DoorState::Open if tile.special => 0.32,
        api::DoorState::Open => 0.20,
        api::DoorState::Solved => 0.28,
        api::DoorState::Claimed => 0.16,
        _ => 0.0,
    };
    let glow_alpha = (base_alpha + h * 0.42 + o * 0.56).clamp(0.0, 0.96);
    let halo_color = if o > 0.05 {
        Color::srgba(1.0, 0.88, 0.52, glow_alpha)
    } else if tile.state == api::DoorState::Open {
        Color::srgba(0.98, 0.76, 0.34, glow_alpha)
    } else {
        Color::srgba(0.95, 0.68, 0.28, glow_alpha)
    };
    let next_shadow = ShadowStyle {
        color: halo_color,
        x_offset: px_fixed(0.0),
        y_offset: px_fixed(if o > 0.05 { 0.0 } else { 2.0 }),
        spread_radius: px_fixed(0.5 + h * 1.5 + o * 4.5),
        blur_radius: px_fixed(10.0 + h * 12.0 + o * 22.0),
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
    if tile.open_progress >= 0.52 {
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
        let f = ease_out_cubic((tile.open_progress / 0.52).clamp(0.0, 1.0));
        ((1.0 - f * 0.82).max(0.15), -34.0 * f)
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

fn attach(
    mut commands: Commands,
    buttons: Query<Entity, Added<ButtonGlow>>,
    mut assets: ResMut<Assets<Light>>,
) {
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
                    ..default()
                },
                MaterialNode(assets.add(Light { params: Vec4::ZERO })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(button).insert_child(0, e);
    }
}

fn animate(
    book: Res<Book>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    interactions: Query<(&Hovered, Has<Pressed>)>,
    glows: Query<(&Glow, &MaterialNode<Light>)>,
    mut assets: ResMut<Assets<Light>>,
) {
    let motion = book.unsolved() && prefs.as_deref().is_none_or(|p| !p.all().reduce_motion);
    for (g, material) in &glows {
        let hover = match interactions.get(g.button) {
            Ok((_, true)) => 1.,
            Ok((h, false)) if h.0 => 0.55,
            _ => 0.,
        };
        let t = if motion {
            time.elapsed_secs().rem_euclid(48.)
        } else {
            0.
        };
        let params = Vec4::new(t, f32::from(motion), hover, f32::from(book.unsolved()));
        if assets
            .get(material.id())
            .is_some_and(|m| m.params != params)
            && let Some(mut m) = assets.get_mut(material.id())
        {
            m.params = params;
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

pub(super) fn mosaic(commands: &mut Commands, parent: Entity, kit: Kit, book: &Book) {
    let Some(c) = &book.calendar else { return };
    let mosaic = commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_shrink: 0.,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.06, 0.11, 0.15)),
            Name::new("Advent winter tavern"),
        ))
        .id();
    commands.entity(parent).add_child(mosaic);
    if let Some(image) = c
        .hero
        .as_ref()
        .and_then(|meta| book.scoped_image(&api::AssetScope::Calendar { year: c.year }, meta))
    {
        commands
            .entity(mosaic)
            .insert(ImageNode::new(image.clone()));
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
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.07, 0.11, 0.92)),
            BorderColor::all(tokens::GOLD.with_alpha(0.55)),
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
        api::DoorState::Open => Color::srgba(0.11, 0.08, 0.04, 0.62),
        api::DoorState::Solved | api::DoorState::Claimed => Color::srgba(0.12, 0.06, 0.025, 0.88),
        api::DoorState::Locked | api::DoorState::Expired => Color::srgba(0.055, 0.042, 0.032, 0.20),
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
                border_radius: BorderRadius::all(px_fixed(6.0)),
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
    let plate = commands
        .spawn((
            DoorPlate,
            UiTransform::default(),
            Node {
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                column_gap: kit.m.px(4.),
                padding: UiRect::axes(kit.m.px(7.), kit.m.px(2.5)),
                border: UiRect::all(px_fixed(if is_open { 1.0 } else { 0.0 })),
                border_radius: BorderRadius::all(px_fixed(5.0)),
                ..default()
            },
            BackgroundColor(if is_open {
                Color::srgba(0.06, 0.14, 0.11, 0.92)
            } else {
                Color::srgba(0.06, 0.04, 0.025, 0.74)
            }),
            BorderColor::all(if is_open {
                if special {
                    tokens::GOLD.with_alpha(0.90)
                } else {
                    tokens::GOLD.with_alpha(0.65)
                }
            } else {
                Color::NONE
            }),
            Pickable::IGNORE,
        ))
        .id();
    let text = commands
        .spawn((
            Text::new(n.to_string()),
            crate::hud::tf_bold(kit.fonts, if n == 24 { kit.m.head } else { kit.m.text }),
            TextColor(if special || is_open {
                if special {
                    tokens::GOLD
                } else {
                    Color::srgb(1.0, 0.96, 0.86)
                }
            } else {
                tokens::INK.with_alpha(0.84)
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
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.82),
                TextColor(tokens::GOLD),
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
                row_gap: kit.m.px(if n == 24 { 8.0 } else { 3.0 }),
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
    let crest = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: kit.m.px(4.5),
                padding: UiRect::axes(
                    kit.m.px(if n == 24 { 10.0 } else { 6.5 }),
                    kit.m.px(if n == 24 { 5.0 } else { 3.0 }),
                ),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.14, 0.08, 0.03, 0.78)),
            BorderColor::all(if is_solved || special {
                tokens::GOLD.with_alpha(0.88)
            } else {
                tokens::GOLD.with_alpha(0.62)
            }),
            Pickable::IGNORE,
        ))
        .id();
    let reward_icon = commands
        .spawn((
            Text::new(reward_glyph.to_string()),
            crate::hud::icon_tf(
                kit.fonts,
                if n == 24 {
                    kit.m.head * 0.90
                } else {
                    kit.m.small * 0.95
                },
            ),
            TextColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    let check_icon = commands
        .spawn((
            Text::new(crate::hud::glyph::CHECK.to_string()),
            crate::hud::icon_tf(
                kit.fonts,
                if n == 24 {
                    kit.m.text * 0.85
                } else {
                    kit.m.small * 0.78
                },
            ),
            TextColor(if special || is_solved {
                Color::srgb(1.0, 0.90, 0.56)
            } else {
                Color::srgb(0.46, 0.92, 0.68)
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(crest)
        .add_children(&[reward_icon, check_icon]);
    crest
}

fn opened_number_pill(commands: &mut Commands, kit: Kit, n: u8, special: bool) -> Entity {
    let num_pill = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(kit.m.px(5.0), kit.m.px(1.0)),
                border_radius: BorderRadius::all(px_fixed(4.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.015, 0.68)),
            Pickable::IGNORE,
        ))
        .id();
    let num_text = commands
        .spawn((
            Text::new(n.to_string()),
            crate::hud::tf_bold(kit.fonts, if n == 24 { kit.m.text } else { kit.m.small }),
            TextColor(if special {
                tokens::GOLD
            } else {
                Color::srgb(0.98, 0.91, 0.76)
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
    use super::{NUMBERS, place};

    #[test]
    fn the_advent_door_shader_accepts_the_native_ui_vertex_input() {
        let prelude = "struct UiVertexOutput { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> };";
        crate::cardmat::tests::check_wgsl(include_str!("light.wesl"), prelude);
        crate::cardmat::tests::check_wgsl(include_str!("door.wesl"), prelude);
    }

    #[test]
    fn door_shader_uses_no_fract_sin_hash() {
        let src = include_str!("door.wesl");
        assert!(
            !src.contains("fract(sin("),
            "door.wesl must not use fract(sin(...)) hashing"
        );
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
