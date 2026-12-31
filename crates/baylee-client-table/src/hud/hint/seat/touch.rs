//! A touch opens one persistent player card. Releasing a held player never
//! doubles as a choice, even if a new targeting question arrived in between.
use super::{Duel, Hint, HintSeat, PlayerId};
use bevy::ecs::system::SystemParam;
use bevy::picking::{hover::HoverMap, pointer::PointerId};
use bevy::prelude::*;
use std::time::Duration;

mod controls;
pub(super) use controls::{backdrop, navigation};

#[derive(Component, Clone, Copy)]
enum Action {
    Dismiss,
    Previous,
    Next,
}

#[derive(Resource, Default)]
pub(crate) struct TouchCard {
    selected: Option<PlayerId>,
    down: Option<Down>,
}

#[derive(Clone, Copy)]
struct Down {
    finger: u64,
    player: PlayerId,
    since: Duration,
    seq: Option<u64>,
    blocked: bool,
}

pub(crate) fn release(mut card: ResMut<TouchCard>) {
    *card = TouchCard::default();
}

impl TouchCard {
    fn step(&mut self, action: Action, duel: &Duel) {
        self.down = None;
        let Some((selected, view)) = self.selected.zip(duel.view.as_ref()) else {
            self.selected = None;
            return;
        };
        let Some(index) = view.seats.iter().position(|seat| seat.player == selected) else {
            self.selected = None;
            return;
        };
        let len = view.seats.len();
        self.selected = match action {
            Action::Dismiss => None,
            Action::Previous => Some(view.seats[(index + len - 1) % len].player),
            Action::Next => Some(view.seats[(index + 1) % len].player),
        };
    }

    fn press(
        &mut self,
        finger: u64,
        held: bool,
        player: PlayerId,
        plate: bool,
        duel: &Duel,
    ) -> bool {
        if let Some(down) = self.down.take().filter(|d| d.finger == finger)
            && (down.blocked || down.player != player || down.seq != sequence(duel))
        {
            return true;
        }
        if self.selected.is_some() {
            // A hold can open the card *before* the release arrives.
            if !held {
                self.selected = (self.selected != Some(player)).then_some(player);
            }
            return true;
        }
        let targeting = duel.interaction.as_ref().is_some_and(|i| {
            matches!(
                i.pending(),
                baylee_engine::choice::Pending::ChooseTargets { .. }
            )
        });
        if held || (plate && !targeting) {
            self.selected = Some(player);
            return true;
        }
        false
    }
}

fn sequence(duel: &Duel) -> Option<u64> {
    duel.view.as_ref().map(|view| view.seq)
}

/// Read from the same click route as the game actions so a gesture can be
/// consumed before it edits a target list or moves the camera.
#[derive(SystemParam)]
pub(crate) struct TouchInput<'w, 's> {
    state: Option<ResMut<'w, TouchCard>>,
    actions: Query<'w, 's, &'static Action>,
    help: Option<Res<'w, crate::ui_button::TouchHelp>>,
}

impl TouchInput<'_, '_> {
    pub(crate) fn control(&mut self, click: &PointerClick, dragged: bool, duel: &Duel) -> bool {
        let Ok(action) = self.actions.get(click.entity) else {
            return false;
        };
        if !dragged && let Some(state) = self.state.as_deref_mut() {
            state.step(*action, duel);
        }
        true
    }

    pub(crate) fn consumes(
        &mut self,
        click: &PointerClick,
        dragged: bool,
        player: PlayerId,
        plate: bool,
        duel: &Duel,
    ) -> bool {
        let PointerId::Touch(id) = click.pointer.id else {
            return false;
        };
        let held = crate::ui_button::held_long(click, self.help.as_deref());
        dragged
            || self
                .state
                .as_deref_mut()
                .map_or(held, |state| state.press(id, held, player, plate, duel))
    }
}

/// Watch the actual finger rather than the mouse cursor a phone may leave
/// behind. A swipe or pinch loses its chance to become a long-press.
#[derive(SystemParam)]
pub(crate) struct TouchClock<'w, 's> {
    state: Option<ResMut<'w, TouchCard>>,
    touches: Option<Res<'w, Touches>>,
    time: Option<Res<'w, Time<Real>>>,
    hover: Option<Res<'w, HoverMap>>,
    parents: Query<'w, 's, &'static ChildOf>,
}

pub(super) type Sources<'w, 's> = Query<'w, 's, (Entity, &'static Hint, &'static HintSeat)>;

impl TouchClock<'_, '_> {
    pub(super) fn dismiss(&mut self) {
        if let Some(state) = self.state.as_deref_mut() {
            *state = TouchCard::default();
        }
    }

    pub(super) fn selected(&mut self, hints: &Sources, duel: &Duel) -> Option<PlayerId> {
        let state = self.state.as_mut()?;
        if let Some(selected) = state.selected {
            if duel
                .view
                .as_ref()
                .is_none_or(|v| !v.seats.iter().any(|s| s.player == selected))
                || !hints.iter().any(|(_, _, seat)| seat.0 == selected)
            {
                state.selected = None;
            }
            return state.selected;
        }
        let touches = self.touches.as_deref()?;
        let mut active = touches.iter();
        let Some(finger) = active.next() else {
            if state.down.is_some() {
                state.down = None;
            }
            return None;
        };
        let id = finger.id();
        let pointer = PointerId::Touch(id);
        let now = self.time.as_deref()?.elapsed();
        let mut down = if let Some(down) = state.down.filter(|d| d.finger == id) {
            down
        } else {
            // Text, awards and click feedback can briefly be the deepest
            // picked node. Capture the seat, not the current piece of ink.
            let (_, _, seat) = self
                .hover
                .as_deref()?
                .get(&pointer)?
                .keys()
                .flat_map(|&hit| std::iter::once(hit).chain(self.parents.iter_ancestors(hit)))
                .find_map(|e| hints.get(e).ok())?;
            Down {
                finger: id,
                player: seat.0,
                since: now,
                seq: sequence(duel),
                blocked: false,
            }
        };
        // A live view revision invalidates a short action in `press`, but
        // may not cancel reading a player across a priority change.
        down.blocked |= active.next().is_some()
            || duel.inspection.consumed(pointer)
            || finger.distance().length_squared() > crate::touch::SLOP.powi(2);
        if !down.blocked && now.saturating_sub(down.since) >= crate::touch::HOLD {
            state.selected = Some(down.player);
            down.blocked = true;
        }
        state.down = Some(down);
        state.selected
    }
}

#[cfg(test)]
mod tests;
