//! The arrow keys over the open pack and the list of sets. The shell's
//! walker knows lists; a pack has rows as well, and an arrow there chooses.
use super::{page::Place, prints::PackCard};
use crate::lobby::{LobbyState, focusing::Kept, orders};
use crate::shellkit::focus::{FocusSystems, Remembered, Stop};
use baylee_cards::draft::DraftPhase;
use baylee_client_core::lobby::draft::grid::{PackLayout, Step};
use bevy::{
    ecs::system::SystemParam,
    input::{ButtonState, keyboard::KeyboardInput},
    input_focus::{FocusCause, InputFocus},
    prelude::*,
};

fn step_of(key: KeyCode) -> Option<Step> {
    Some(match key {
        KeyCode::ArrowLeft => Step::Left,
        KeyCode::ArrowRight => Step::Right,
        KeyCode::ArrowUp => Step::Up,
        KeyCode::ArrowDown => Step::Down,
        _ => return None,
    })
}

/// Tiles in one row of the list of sets, on the list.
#[derive(Component)]
pub(super) struct Columns(pub u16);

/// How the pack's cards stand, on their holder.
#[derive(Component)]
pub(super) struct Shape(pub PackLayout);

/// The ring, and everything that remembers where it stood.
#[derive(SystemParam)]
struct Ring<'w, 's> {
    focus: ResMut<'w, InputFocus>,
    remembered: ResMut<'w, Remembered>,
    kept: ResMut<'w, Kept>,
    stops: Query<'w, 's, (Entity, &'static Stop)>,
}

impl Ring<'_, '_> {
    fn at(&self) -> Option<Stop> {
        let (_, stop) = self.stops.get(self.focus.get()?).ok()?;
        Some(*stop)
    }

    fn items(&self, id: &str) -> usize {
        self.stops
            .iter()
            .filter(|(_, s)| s.table == orders::DRAFT.name && s.id == id)
            .count()
    }

    fn go(&mut self, id: &str, item: usize) {
        let found = self
            .stops
            .iter()
            .find(|(_, s)| {
                s.table == orders::DRAFT.name && s.id == id && usize::from(s.item) == item
            })
            .map(|(entity, stop)| (entity, *stop));
        if let Some((entity, stop)) = found {
            self.focus.set(entity, FocusCause::Navigated);
            // Kept now: the choice this makes has the page drawn again.
            self.remembered.0 = Some(stop);
            self.kept.keep(stop);
        }
    }
}

/// The tile an arrow leads to in a list of `count` with `row` beside each
/// other. An edge holds.
fn tile(count: usize, row: usize, at: usize, step: Step) -> usize {
    let to = match step {
        Step::Left => at.saturating_sub(1),
        Step::Right => at + 1,
        Step::Up => at.checked_sub(row).unwrap_or(at),
        Step::Down if at + row < count => at + row,
        Step::Down => at,
    };
    to.min(count.saturating_sub(1))
}

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn arrows(
    mut keys: MessageReader<KeyboardInput>,
    mut ring: Ring,
    packs: Query<&PackCard>,
    shapes: Query<&Shape>,
    lists: Query<&Columns>,
    mut state: ResMut<LobbyState>,
    mut was: Local<Option<Stop>>,
    places: Query<&Place>,
    mut place: Local<Option<Place>>,
) {
    let step = keys
        .read()
        .filter(|key| key.state == ButtonState::Pressed)
        .filter_map(|key| step_of(key.key_code))
        .last();
    let before = was.take().filter(|stop| stop.table == orders::DRAFT.name);
    if let Some((before, step)) = before.zip(step) {
        let at = usize::from(before.item);
        match before.id {
            "pack" => {
                if let Some(shape) = shapes.iter().next() {
                    let to = shape.0.step(packs.iter().count(), at, step);
                    ring.go("pack", to);
                    if state.draft.card != Some(to) {
                        state.draft.card = Some(to);
                        state.draft.look = false;
                        state.draft.moved = false;
                    }
                }
            }
            "sets" => {
                let row = lists.iter().next().map_or(1, |c| usize::from(c.0));
                let to = tile(ring.items("sets"), row, at, step);
                ring.go("sets", to);
            }
            _ => {}
        }
    }
    // A new pack begins at its first card, chosen by nobody yet; any other new
    // page at what it is there for, where the ring lost its place.
    let shown = places.iter().next().copied();
    if *place != shown {
        *place = shown;
        let at = ring.at();
        let elsewhere = at.is_some_and(|stop| stop.table != orders::DRAFT.name);
        if let Some(shown) = shown.filter(|_| !elsewhere && !state.settings_open()) {
            if shown.phase == Some(DraftPhase::Picking) && !packs.is_empty() {
                ring.go("pack", 0);
            } else if at.is_none() && shown.seated {
                for id in ["start", "play", "build", "save", "leave"] {
                    if ring.items(id) > 0 {
                        ring.go(id, 0);
                        break;
                    }
                }
            }
        }
    }
    *was = ring.at();
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        arrows
            .after(FocusSystems)
            .before(crate::lobby::focusing::follow_focus)
            .run_if(in_state(crate::DuelPhase::Closed)),
    );
}
