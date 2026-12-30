//! The controller's button at what it takes: Accept at the control in the ring
//! or at the card under the cursor, Send at the button it presses. What has
//! the sign written on it already gets no second one.

use baylee_client_core::interaction::Prompt;
use bevy::ecs::system::SystemParam;

#[allow(clippy::wildcard_imports)] // the overlay's own vocabulary
use super::*;
use crate::hud::{PromptAction, PromptButton, keycap};
use crate::pad::{InHand, glance, sign};

/// A button's sign at what it takes.
#[derive(Component, Clone, PartialEq, Debug)]
pub(super) struct Badge {
    /// What the button does.
    pub(super) takes: Action,
    sign: String,
    heard: bool,
}

/// The size of a sign and of the disc it lies on, in the window's own points.
const SIGN: f32 = 13.0;
const DISC: f32 = 24.0;

/// What carries a sign, and the buttons that send.
#[derive(SystemParam)]
pub(super) struct Carries<'w, 's> {
    duel: Option<Res<'w, crate::Duel>>,
    within: Query<'w, 's, &'static Children>,
    signs: Query<'w, 's, (), With<Sign>>,
    nodes: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform)>,
    sends: Query<
        'w,
        's,
        (
            Entity,
            &'static PromptButton,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static InheritedVisibility,
        ),
    >,
}

impl Carries<'_, '_> {
    fn signed(&self, control: Entity) -> bool {
        self.within
            .iter_descendants(control)
            .any(|at| self.signs.contains(at))
    }

    /// Whether Accept does anything with a card.
    fn takes(&self, card: baylee_core::ids::ObjectId) -> bool {
        let Some(duel) = self.duel.as_deref() else {
            return false;
        };
        let Some(question) = duel.interaction.as_ref().filter(|i| i.is_mine()) else {
            return false;
        };
        if matches!(question.prompt(), Prompt::Priority) {
            return duel.board.as_ref().is_some_and(|board| {
                board
                    .hand
                    .iter()
                    .any(|held| held.id == card && (held.playable || held.reachable))
            });
        }
        question.is_selectable(card)
    }

    /// Where the button that sends is drawn without its sign, in the display's
    /// own pixels.
    fn unsigned(&self) -> Option<(Entity, Rect)> {
        self.sends
            .iter()
            .filter(|(entity, button, node, _, seen)| {
                button.action == PromptAction::Confirm
                    && seen.get()
                    && node.size().min_element() > 0.0
                    && !self.signed(*entity)
            })
            .map(|(entity, _, node, at, _)| (entity, drawn_at(node, at)))
            .next()
    }
}

/// The controller as it stands in this frame.
type Stands<'w> = (
    Option<Res<'w, Reached>>,
    Option<Res<'w, Pads>>,
    Res<'w, Wheel>,
    InHand<'w>,
    Option<Res<'w, Time<Real>>>,
);

/// Draws the signs where they belong in this frame.
pub(super) fn badges(
    (reached, pads, wheel, hand, clock): Stands,
    cards: glance::Cards,
    carries: Carries,
    fonts: Option<Res<UiFonts>>,
    (ui, windows): Scaled,
    mut drawn: Query<(Entity, &Badge, &mut Node)>,
    mut commands: Commands,
) {
    let mut wanted: Vec<(Badge, Vec2)> = Vec::new();
    let ui = ui.map_or(1.0, |ui| ui.0.max(f32::EPSILON));
    let window = windows.single().ok();
    if let Some((((signs, pads), clock), window)) = hand
        .signs()
        .zip(pads.filter(|pads| pads.at_table() && !wheel.open))
        .zip(clock)
        .zip(window)
    {
        let by = window.scale_factor();
        let reached = reached.and_then(|reached| reached.0);
        let mut badge = |takes: Action, heard: bool, at: Vec2| {
            if let Some(sign) = sign(signs, takes) {
                wanted.push((Badge { takes, sign, heard }, at));
            }
        };
        if let Some(at) = reached {
            if !carries.signed(at.control)
                && let Ok((node, place)) = carries.nodes.get(at.control)
            {
                let heard = pads.ripe() && at.hears(pads.guard(), clock.elapsed_secs_f64());
                let place = drawn_at(node, place);
                // Not the upper corner, where a cross means "close".
                badge(Action::ActivateCard, heard, place.max / by);
            }
        } else if let Some(card) = cards.focus().filter(|at| carries.takes(at.card)) {
            let top = Vec2::new(card.place.center().x, card.place.min.y);
            badge(Action::ActivateCard, true, top);
        }
        if let Some((entity, place)) = carries.unsigned()
            && reached.is_none_or(|at| at.control != entity)
        {
            badge(Action::Confirm, pads.ripe(), place.min / by);
        }
        // At the window's edge it would be cut in half.
        let half = Vec2::splat(DISC / 2.0 + 1.0);
        let size = Vec2::new(window.width(), window.height());
        for (_, at) in &mut wanted {
            *at = (at.clamp(half, (size - half).max(half)) - DISC / 2.0) / ui;
        }
    }
    for (entity, badge, mut node) in &mut drawn {
        if let Some(at) = wanted.iter().position(|(wants, _)| wants == badge) {
            let (_, at) = wanted.swap_remove(at);
            let (left, top) = (px(at.x), px(at.y));
            if (node.left, node.top) != (left, top) {
                (node.left, node.top) = (left, top);
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some(fonts) = fonts else { return };
    for (badge, at) in wanted {
        let ink = CANDLE.with_alpha(if badge.heard { 1.0 } else { WAITS });
        let cap = keycap(
            &mut commands,
            &fonts,
            &badge.sign,
            DOCK_GROUND,
            ink,
            DOCK_EDGE,
            SIGN / ui,
        );
        let disc = (
            Node {
                position_type: PositionType::Absolute,
                left: px(at.x),
                top: px(at.y),
                width: px(DISC / ui),
                height: px(DISC / ui),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(DOCK_GROUND),
            above(z::TOOLTIP - 1),
        );
        commands.spawn((badge, disc)).add_child(cap);
    }
}
