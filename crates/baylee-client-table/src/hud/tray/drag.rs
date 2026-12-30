//! Carrying a card of an order: from one tray to another, or to another place
//! in its own.
//!
//! The card itself goes with the pointer and leaves its place open. Where it
//! would go is a line between two cards, or the whole tray when it is over
//! none. Let go of anywhere else it lies where it lay. Pressing a card and
//! then a place does the same, and so do the keys.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::hud::{ArrangeTray, HudRoot};
use baylee_client_core::arrange::Row;
use bevy::picking::events::{PointerMove, PointerPress};
use bevy::picking::pointer::{PointerButton, PointerId};
use bevy::ui::{GlobalZIndex, OverrideClip, UiGlobalTransform};

/// How far a pointer travels before a press is a carry.
const SLOP: f32 = 6.0;
/// The carried card stands this much larger.
const LIFTED: f32 = 1.05;
/// Over everything of the dialog's while it is carried.
pub(super) const OVER_ALL: GlobalZIndex = GlobalZIndex(40);

/// A card under a pressed pointer.
#[derive(Clone, Copy)]
struct Pressed {
    pointer: PointerId,
    object: ObjectId,
    from: Vec2,
    at: Vec2,
}

/// The card that is carried, and what of the press is still to be told.
#[derive(Resource, Default)]
pub struct CardDrag {
    pressed: Option<Pressed>,
    carries: bool,
    /// Frames in which a click is the end of a carry.
    spent: u8,
}

impl CardDrag {
    /// Whether the click arriving now is the end of a carry, and so no click.
    #[must_use]
    pub const fn takes_the_click(&self) -> bool {
        self.carries || self.spent > 0
    }
}

/// The line where a carried card would go.
#[derive(Component)]
pub struct DropLine;

/// The cards of the dialog where they stand.
type Cards<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static TrayCard,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static mut UiTransform,
    ),
>;

/// The trays, and the line in them.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Trays<'w, 's> {
    grounds: Query<
        'w,
        's,
        (
            &'static ArrangeTray,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    lines: Query<'w, 's, Entity, With<DropLine>>,
    root: Query<'w, 's, Entity, With<HudRoot>>,
    parents: Query<'w, 's, &'static ChildOf>,
}

/// Where a pointer is held, and by what.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Hand<'w, 's> {
    downs: MessageReader<'w, 's, PointerPress>,
    moves: MessageReader<'w, 's, PointerMove>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    touches: Option<Res<'w, Touches>>,
}

impl Hand<'_, '_> {
    fn holds(&self, pointer: PointerId) -> bool {
        match pointer {
            PointerId::Touch(id) => self
                .touches
                .as_ref()
                .is_some_and(|touches| touches.get_pressed(id).is_some()),
            _ => self
                .mouse
                .as_ref()
                .is_some_and(|mouse| mouse.pressed(MouseButton::Left)),
        }
    }
}

/// Where a card let go of at `at` would lie: the row, how many cards before
/// it, and the line to draw, as its middle and its height.
type Place = (Row, usize, Option<(Vec2, f32)>);

/// The place under a pointer at `at`, in the window's own pixels.
fn place_under(
    at: Vec2,
    carried: ObjectId,
    order: &baylee_client_core::arrange::Arrangement,
    cards: &Cards,
    trays: &Trays,
) -> Option<Place> {
    let over = cards.iter().find(|(_, card, node, place, _)| {
        card.object != carried
            && order.slot(card.object).is_some()
            && node.contains_point(**place, at)
    });
    if let Some((_, card, node, place, _)) = over {
        let (row, index) = order.slot(card.object)?;
        let after = at.x > place.translation.x;
        // Counted without the carried card, which has left its place.
        let left = order
            .slot(carried)
            .is_some_and(|(own, i)| own == row && i < index);
        let before = index + usize::from(after) - usize::from(left);
        let side = if after { 0.5 } else { -0.5 };
        let line = place.translation + Vec2::X * side * node.size().x;
        return Some((row, before, Some((line, node.size().y))));
    }
    let (tray, ..) = trays
        .grounds
        .iter()
        .find(|(_, node, place)| node.contains_point(**place, at))?;
    let others = order.cards(tray.0).iter().filter(|id| **id != carried);
    Some((tray.0, others.count(), None))
}

/// Carries the card. After the rebuild that follows its being taken up, and
/// before the layout, so that it is never seen where it is not.
#[allow(clippy::too_many_arguments)] // a pointer, what it carries, and where that lies
pub fn carry_the_cards(
    mut commands: Commands,
    mut hand: Hand,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    mut drag: ResMut<CardDrag>,
    mut duel: ResMut<crate::Duel>,
    mut spots: ResMut<super::settle::CardSpots>,
    mut cards: Cards,
    trays: Trays,
) {
    let drag = drag.bypass_change_detection();
    drag.spent = drag.spent.saturating_sub(1);
    let orders = duel.trigger_sheet.is_none()
        && duel.browser.answers_here(duel.interaction.as_ref())
        && !trays.grounds.is_empty();
    if !orders {
        hand.downs.clear();
        hand.moves.clear();
        drag.pressed = None;
        drag.carries = false;
        for line in &trays.lines {
            commands.entity(line).try_despawn();
        }
        return;
    }
    for down in hand.downs.read() {
        let card = std::iter::once(down.entity)
            .chain(trays.parents.iter_ancestors(down.entity))
            .find_map(|entity| cards.get(entity).ok());
        if let (PointerButton::Primary, None, Some((_, card, ..))) =
            (down.button, drag.pressed, card)
        {
            let at = down.pointer.location().position;
            drag.pressed = Some(Pressed {
                pointer: down.pointer.id,
                object: card.object,
                from: at,
                at,
            });
        }
    }
    let Some(mut pressed) = drag.pressed else {
        hand.moves.clear();
        return;
    };
    for moved in hand.moves.read() {
        if moved.pointer.id == pressed.pointer {
            pressed.at = moved.pointer.location().position;
        }
    }
    drag.pressed = Some(pressed);
    let slop = if pressed.pointer.is_touch() {
        crate::ui_button::TOUCH_SLOP
    } else {
        SLOP
    };
    let held = hand.holds(pressed.pointer);
    if held && !drag.carries && pressed.at.distance(pressed.from) > slop {
        drag.carries = take_up(&mut duel, pressed.object);
        if !drag.carries {
            drag.pressed = None;
            return;
        }
    }
    let factor = windows.iter().next().map_or(1.0, Window::scale_factor);
    let ui = ui.as_deref().map_or(1.0, |ui| ui.0);
    let place = drag
        .carries
        .then(|| duel.interaction.as_ref()?.arrangement())
        .flatten()
        .and_then(|order| place_under(pressed.at * factor, pressed.object, order, &cards, &trays));
    if held {
        if drag.carries {
            draw_the_carry(&mut commands, pressed, ui, &mut cards);
            draw_the_line(
                &mut commands,
                place.and_then(|(.., line)| line),
                factor * ui,
                &trays,
            );
        }
        return;
    }
    drag.pressed = None;
    if !drag.carries {
        return;
    }
    drag.carries = false;
    drag.spent = 2;
    draw_the_line(&mut commands, None, factor * ui, &trays);
    // It settles from where it was let go of.
    spots.let_go(pressed.object);
    if let Some(order) = duel.building() {
        let placed = place.is_some_and(|(row, before, _)| order.place_held_at(row, before));
        if !placed {
            order.toggle(pressed.object);
        }
    }
}

/// Takes `card` up, whatever was held before. Whether it is held now.
fn take_up(duel: &mut crate::Duel, card: ObjectId) -> bool {
    let Some(asked) = duel.building() else {
        return false;
    };
    let held = |asked: &baylee_client_core::Interaction| {
        asked
            .arrangement()
            .and_then(baylee_client_core::arrange::Arrangement::held)
    };
    match held(asked) {
        Some(now) if now == card => return true,
        Some(now) => {
            asked.toggle(now);
        }
        None => {}
    }
    asked.toggle(card);
    held(asked) == Some(card)
}

/// The card under the pointer, over everything of the dialog's.
fn draw_the_carry(commands: &mut Commands, pressed: Pressed, ui: f32, cards: &mut Cards) {
    let by = (pressed.at - pressed.from) / ui;
    for (entity, card, _, _, mut transform) in cards {
        if card.object == pressed.object {
            transform.translation = Val2::px(by.x, by.y);
            transform.scale = Vec2::splat(LIFTED);
            commands.entity(entity).try_insert((OverrideClip, OVER_ALL));
        }
    }
}

/// Shows the line where the card would go, `line` in the window's pixels, or
/// takes it away.
fn draw_the_line(commands: &mut Commands, line: Option<(Vec2, f32)>, scale: f32, trays: &Trays) {
    const WIDE: f32 = 4.0;
    let Some((middle, high)) = line else {
        for line in &trays.lines {
            commands.entity(line).try_despawn();
        }
        return;
    };
    let (middle, high) = (middle / scale, high / scale);
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(middle.x - WIDE / 2.0),
        top: px(middle.y - high / 2.0),
        width: px(WIDE),
        height: px(high),
        border_radius: BorderRadius::MAX,
        ..default()
    };
    if let Some(line) = trays.lines.iter().next() {
        commands.entity(line).try_insert(node);
        return;
    }
    let line = commands
        .spawn((
            DropLine,
            node,
            BackgroundColor(palette::CANDLE),
            super::looks::glow(8.0),
            GlobalZIndex(OVER_ALL.0 - 1),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(root) = trays.root.iter().next() {
        crate::hud::add_child_if_alive(commands, root, line);
    }
}
