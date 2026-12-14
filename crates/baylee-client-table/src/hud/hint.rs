//! A control's name, in words, under a pointer that rests on it.
//!
//! The players' chips and the seats' plates say what they say in icons and
//! numbers (the owner, 08.10.2026: *"compact icons + numbers, tooltips /
//! accessible names"*). [`Hint`] is the sentence behind them — the seat's
//! name, life, every count and the floating mana in words
//! (`client_core::seatplate::SeatPlate::describe`) — and is what the pointer
//! is told when it rests on the control, what `/state` reports as the
//! control's name, and what a screen reader would be handed.
//!
//! A seat's hint ([`HintSeat`]) also says the two states its top-edge lines
//! show — its turn, the table waiting on it — while they hold, read when the
//! bubble opens, so the lines' meaning is never colour alone.
//!
//! A seat routes to one detailed card, including the account when available.
//! Other hints share a bubble. It is placed once, when the hovered control
//! changes, beside where the pointer entered it, and then left alone: a
//! tooltip that chased the pointer would relayout the interface on every
//! frame the pointer moved. For fingers, the shell presents a larger shared
//! help panel on hold. Seat cards have their own touch controls.

#[allow(clippy::wildcard_imports)] // the HUD's own vocabulary
use super::*;
pub mod seat;

/// The words a control is named by.
#[derive(Component, Clone, PartialEq, Eq, Debug)]
#[require(bevy::picking::hover::PickingInteraction)]
pub struct Hint(pub String);

/// The one bubble that says the hovered control's [`Hint`].
#[derive(Component, Default)]
pub struct HintBubble {
    /// The control it is saying, so a pointer resting on it costs nothing.
    shown: Option<Entity>,
}

/// The bubble's text size.
const HINT_PT: f32 = 11.0;

/// Where the bubble stands from the pointer.
const HINT_OFFSET: Vec2 = Vec2::new(14.0, 20.0);

/// The widest the bubble grows before it wraps.
const HINT_MAX_W: f32 = 340.0;

/// Keep all four corners of a rotated control clear, including when a
/// scaled table is shown on a high-density monitor. Bevy's inverse factor already
/// includes both DPI and `UiScale`.
fn hint_bounds(owner: &ComputedNode, position: &UiGlobalTransform) -> Rect {
    let axes = position.matrix2;
    let extent = axes.x_axis.abs() * owner.size().x + axes.y_axis.abs() * owner.size().y;
    let factor = owner.inverse_scale_factor();
    Rect::from_center_size(position.translation * factor, extent * factor)
}

/// Shows the hovered control's hint, and hides it when nothing named is
/// under the pointer.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system
pub fn show_hint(
    mut commands: Commands,
    touch: Option<Res<crate::ui_button::TouchHelp>>,
    fonts: Res<UiFonts>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    hints: Query<(
        Entity,
        &Hint,
        &bevy::picking::hover::PickingInteraction,
        Option<&HintSeat>,
    )>,
    (duel, settings, focus): (
        Option<Res<Duel>>,
        Option<Res<crate::settings::ClientSettings>>,
        Option<Res<bevy::input_focus::InputFocus>>,
    ),
    transforms: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut bubble: Query<(
        Entity,
        &mut HintBubble,
        &mut Node,
        &mut Visibility,
        &Children,
    )>,
    mut texts: Query<&mut Text>,
    mut requested: ResMut<seat::Request>,
) {
    use bevy::picking::hover::PickingInteraction;
    let pointer_hit = hints.iter().find(|(_, _, i, seat)| {
        **i == PickingInteraction::Hovered || (seat.is_some() && **i == PickingInteraction::Pressed)
    });
    let from_pointer = pointer_hit.is_some();
    let active = pointer_hit.or_else(|| {
        focus
            .as_ref()
            .and_then(|f| f.get())
            .and_then(|e| hints.get(e).ok())
    });
    let active = active.filter(|_| !touch.is_some_and(|input| input.active()));
    let subject = active.and_then(|(entity, _, _, seat)| seat.map(|s| (entity, s.0)));
    requested.set_if_neq(seat::Request(subject));
    let active = active.filter(|(_, _, _, seat)| seat.is_none());
    let Ok((_, mut state, mut node, mut seen, children)) = bubble.single_mut() else {
        if active.is_some() {
            spawn_bubble(&mut commands, &fonts);
        }
        return;
    };
    let Some((control, hint, _, _)) = active else {
        if state.shown.is_some() {
            state.shown = None;
            *seen = Visibility::Hidden;
        }
        return;
    };
    let focus_box = (!from_pointer).then(|| {
        transforms
            .get(control)
            .ok()
            .filter(|(c, _)| c.size().x > 0.0 && c.size().y > 0.0)
    });
    if matches!(focus_box, Some(None)) {
        if state.shown.is_some() {
            state.shown = None;
            *seen = Visibility::Hidden;
        }
        return;
    }
    let same_control = state.shown == Some(control);
    if same_control
        && !duel.as_ref().is_some_and(Res::is_changed)
        && !settings.as_ref().is_some_and(Res::is_changed)
    {
        return;
    }
    let words = hint.0.clone();
    if let Some(mut text) = children.first().and_then(|c| texts.get_mut(*c).ok())
        && text.0 != words
    {
        text.0 = words;
    }
    if same_control {
        return;
    }
    state.shown = Some(control);
    let (window, pointer) = windows.single().ok().map_or_default(|w| {
        (
            crate::hud::scale::space(w, ui.as_deref()),
            crate::hud::scale::cursor(w, ui.as_deref()).unwrap_or_default(),
        )
    });
    let anchor = if let Some(Some((computed, xf))) = focus_box {
        let owner = hint_bounds(computed, xf);
        Vec2::new(owner.min.x, owner.max.y + 6.0)
    } else {
        pointer + HINT_OFFSET
    };
    // Kept inside the window: a bubble past the right edge flips to the
    // pointer's left, one past the bottom stands above it.
    let left = if anchor.x + HINT_MAX_W > window.x && window.x > 0.0 {
        (window.x - HINT_MAX_W - EDGE).max(EDGE)
    } else {
        anchor.x.max(EDGE)
    };
    let top = if anchor.y + 60.0 > window.y && window.y > 0.0 {
        (anchor.y - 60.0).max(EDGE)
    } else {
        anchor.y.max(EDGE)
    };
    node.left = px(left);
    node.top = px(top);
    *seen = Visibility::Inherited;
}

/// The bubble, hidden until a hint shows.
fn spawn_bubble(commands: &mut Commands, fonts: &UiFonts) {
    commands.spawn((
        HintBubble::default(),
        crate::table::DuelStage,
        Node {
            position_type: PositionType::Absolute,
            max_width: px(HINT_MAX_W),
            padding: UiRect::axes(px(9), px(5)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(palette::LOG_GLASS_TOP.with_alpha(0.96)),
        BorderColor::all(palette::LOG_GLASS_EDGE),
        palette::elevation_pill(),
        GlobalZIndex(G_HINT),
        Visibility::Hidden,
        Pickable::IGNORE,
        children![(
            Text::new(String::new()),
            tf(fonts, HINT_PT),
            TextColor(palette::DIALOG_INK),
            Pickable::IGNORE,
        )],
    ));
}

/// The bubble's rung: above the table's HUD, zone sheets, game menu and
/// floating chat/vault dialogs (`900..970`), so disabled-control explanations
/// on modal sheets are never buried underneath the sheet they explain.
const G_HINT: i32 = 1200;
