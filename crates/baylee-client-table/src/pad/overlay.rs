//! What a controller sees at the table: the ring on the control it stands on,
//! the menu round the stick, and how far the skip has been held.

use std::f32::consts::{FRAC_PI_4, TAU};

use baylee_client_core::Lang;
use baylee_client_core::padmap::Skipped;
use baylee_client_core::padmap::wheel::{WHEEL, name as wheel_name};
use baylee_client_core::prefs::Action;
use bevy::prelude::*;
use bevy::ui::{
    AngularColorStop, BackgroundGradient, ComputedNode, ConicGradient, UiGlobalTransform,
    UiPosition,
};

use super::reach::Reached;
use super::reach::drawn_at;
use super::wheel::Wheel;
use super::{Pads, wheel};
use crate::hud::palette::{CANDLE, DOCK_EDGE, DOCK_GROUND, DOCK_INK};
use crate::hud::{UiFonts, tf_bold};
use crate::shellkit::tokens::z;

/// The ring on a control.
#[derive(Component)]
pub(super) struct Ring;

/// The picture of a controller's button, and the colour it was drawn in.
#[derive(Component)]
pub struct Sign(pub Color);

/// How much is left of the ring and of the sending button's sign while a press
/// would not be heard yet, so that one that comes too soon explains itself.
const WAITS: f32 = 0.45;

/// The menu, as it was drawn.
#[derive(Component, Clone, Copy, PartialEq)]
struct Menu(Wheel);

/// The skip's ring, and the part of it that fills.
#[derive(Component)]
struct Skips(Skipped);
#[derive(Component)]
struct Fills;

/// How far the ring stands off its control, and its line.
const OFF: f32 = 3.0;
const LINE: f32 = 2.5;

/// How far the deeds stand from the middle, and the ground under them.
const FAR: f32 = 150.0;
const GROUND: f32 = 460.0;
const DEED_W: f32 = 140.0;
const DEED_H: f32 = 40.0;

pub(super) fn install(app: &mut App) {
    app.init_resource::<wheel::Wheel>().add_systems(
        PostUpdate,
        (ring, sends, menu, skip).before(bevy::ui::UiSystems::Layout),
    );
}

/// Dims the sign of the button that sends for as long as it is not heard.
fn sends(
    pads: Option<Res<Pads>>,
    hand: super::InHand,
    mut signs: Query<(&Text, &Sign, &mut TextColor)>,
) {
    let Some((pads, signs_of)) = pads.zip(hand.signs()) else {
        return;
    };
    let waits = pads.at_table() && !pads.ripe();
    let send = waits
        .then(|| super::sign(signs_of, Action::Confirm))
        .flatten();
    for (text, sign, mut ink) in &mut signs {
        let dim = send.as_ref().is_some_and(|send| *send == text.0);
        let alpha = sign.0.alpha() * if dim { WAITS } else { 1.0 };
        ink.set_if_neq(TextColor(sign.0.with_alpha(alpha)));
    }
}

fn above(z: i32) -> (GlobalZIndex, Pickable) {
    (GlobalZIndex(z), Pickable::IGNORE)
}

/// Puts the ring round the control that was reached, where it stood in the
/// last frame.
fn ring(
    reached: Option<Res<Reached>>,
    pads: Option<Res<Pads>>,
    clock: Option<Res<Time<Real>>>,
    places: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut rings: Query<(Entity, &mut Node, &mut BorderColor), With<Ring>>,
    mut commands: Commands,
) {
    let reached = reached.and_then(|reached| reached.0);
    let hears = pads
        .zip(clock)
        .zip(reached)
        .is_none_or(|((pads, clock), at)| {
            pads.ripe() && at.hears(pads.guard(), clock.elapsed_secs_f64())
        });
    let ink = BorderColor::all(CANDLE.with_alpha(if hears { 1.0 } else { WAITS }));
    let at = reached
        .and_then(|at| places.get(at.control).ok())
        .map(|(node, at)| {
            let (by, drawn) = (node.inverse_scale_factor(), drawn_at(node, at));
            Rect::from_corners(drawn.min * by, drawn.max * by).inflate(OFF + LINE)
        });
    let Some(place) = at else {
        for (ring, ..) in &rings {
            commands.entity(ring).despawn();
        }
        return;
    };
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(place.min.x),
        top: px(place.min.y),
        width: px(place.width()),
        height: px(place.height()),
        border: UiRect::all(px(LINE)),
        border_radius: BorderRadius::all(px(8.0)),
        ..default()
    };
    if let Ok((_, mut standing, mut drawn)) = rings.single_mut() {
        standing.set_if_neq(node);
        drawn.set_if_neq(ink);
        return;
    }
    commands.spawn((Ring, node, ink, above(z::TOOLTIP - 2)));
}

fn words(commands: &mut Commands, fonts: &UiFonts, text: &str, size: f32, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf_bold(fonts, size),
            TextColor(ink),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id()
}

/// A round ground in the middle of the window.
fn disc(commands: &mut Commands, across: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: px(across),
                height: px(across),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(DOCK_GROUND),
            BorderColor::all(DOCK_EDGE),
            Pickable::IGNORE,
        ))
        .id()
}

/// What holds a disc in the middle of the window, above everything.
fn middle() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        above(z::TOOLTIP - 1),
    )
}

/// The eight deeds round the middle, the chosen one lit.
fn menu(
    wheel: Res<Wheel>,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    standing: Query<(Entity, &Menu)>,
    mut commands: Commands,
) {
    if standing
        .iter()
        .any(|(_, menu)| wheel.open && menu.0 == *wheel)
    {
        return;
    }
    for (menu, _) in &standing {
        commands.entity(menu).despawn();
    }
    let Some(fonts) = fonts.filter(|_| wheel.open) else {
        return;
    };
    let lang = settings.map_or(Lang::En, |settings| Lang::of(&settings.lang));
    // A telephone is lower than the menu is at a desk.
    let high = windows.single().map_or(720.0, Window::height);
    let by = (high / (GROUND + 16.0)).min(1.0);
    let ground = disc(&mut commands, GROUND * by);
    for (at, deed) in WHEEL.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // one of eight
        let (aside, up) = (at as f32 * FRAC_PI_4).sin_cos();
        let (x, y) = (GROUND / 2.0 + aside * FAR, GROUND / 2.0 - up * FAR);
        let lit = wheel.at == Some(at);
        let (ink, fill) = if lit {
            (DOCK_GROUND, CANDLE)
        } else {
            (DOCK_INK, Color::NONE)
        };
        let face = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px((x - DEED_W / 2.0) * by),
                    top: px((y - DEED_H / 2.0) * by),
                    width: px(DEED_W * by),
                    min_height: px(DEED_H * by),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::all(px(4.0)),
                    border_radius: BorderRadius::all(px(8.0)),
                    ..default()
                },
                BackgroundColor(fill),
                Pickable::IGNORE,
            ))
            .id();
        let text = words(
            &mut commands,
            &fonts,
            wheel_name(deed, lang),
            (15.0 * by).max(12.0),
            ink,
        );
        commands.entity(face).add_child(text);
        commands.entity(ground).add_child(face);
    }
    commands.spawn((Menu(*wheel), middle())).add_child(ground);
}

/// How far round the ring is, of the stage it is at.
fn filled(by: f32) -> BackgroundGradient {
    let end = by.fract() * TAU;
    let rest = DOCK_EDGE.with_alpha(0.35);
    BackgroundGradient::from(ConicGradient::new(
        UiPosition::CENTER,
        vec![
            AngularColorStop::new(CANDLE, 0.0),
            AngularColorStop::new(CANDLE, end),
            AngularColorStop::new(rest, end),
            AngularColorStop::new(rest, TAU),
        ],
    ))
}

/// The ring of the skip: it fills once for the next phase and once more for
/// the next turn, and says which of the two letting go would do.
fn skip(
    pads: Res<Pads>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    standing: Query<(Entity, &Skips)>,
    mut fills: Query<&mut BackgroundGradient, With<Fills>>,
    mut commands: Commands,
) {
    /// A press that is no hold draws nothing.
    const SEEN_AFTER: f32 = 0.2;
    let open = phase.is_some_and(|phase| *phase.get() == crate::DuelPhase::Playing);
    let by = pads.filling().filter(|by| open && *by > SEEN_AFTER);
    let stage = by.map(|by| {
        if by < 1.0 {
            Skipped::Phase
        } else {
            Skipped::Turn
        }
    });
    if let (Some(by), Ok((_, skips))) = (by, standing.single())
        && Some(skips.0) == stage
    {
        for mut gradient in &mut fills {
            *gradient = filled(by);
        }
        return;
    }
    for (ring, _) in &standing {
        commands.entity(ring).despawn();
    }
    let (Some(by), Some(stage), Some(fonts)) = (by, stage, fonts) else {
        return;
    };
    let lang = settings.map_or(Lang::En, |settings| Lang::of(&settings.lang));
    let ring = commands
        .spawn((
            Fills,
            Node {
                width: px(136.0),
                height: px(136.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            filled(by),
            Pickable::IGNORE,
        ))
        .id();
    let ground = disc(&mut commands, 116.0);
    let action: Action = stage.action();
    let text = words(
        &mut commands,
        &fonts,
        action.label().text(lang),
        15.0,
        DOCK_INK,
    );
    commands.entity(ground).add_child(text);
    commands.entity(ring).add_child(ground);
    commands.spawn((Skips(stage), middle())).add_child(ring);
}
