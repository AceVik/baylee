//! The keys that belong to the trigger sheet alone: a number puts the row
//! taken up at that place, or walks to it, and a letter is the key the
//! control's tooltip names. `docs/keyboard-map.md` §"The order of triggers".

use super::Fired;
use crate::Duel;
use crate::hud::tray::triggers::{TriggerPress, press};
use crate::triggersheet as sorting;
use baylee_client_core::arrange::Arrangement;
use baylee_client_core::prefs::Action;
use baylee_client_core::triggerorder::ways::Way;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use std::time::Duration;

/// How long a second digit still belongs to the first.
const TYPING: Duration = Duration::from_millis(900);

/// What a letter presses.
fn letter(
    sheet: &baylee_client_core::triggerorder::sheet::Sheet,
    of: char,
) -> Option<TriggerPress> {
    let way = match of {
        'x' => return Some(TriggerPress::Fold),
        'i' => return Some(TriggerPress::Counts),
        'g' => return sheet.can_group().then_some(TriggerPress::Group),
        'r' => Way::Reverse,
        'l' => Way::Last,
        'c' => Way::Came,
        'k' => Way::BySource,
        'o' => Way::OptionalFirst,
        't' => Way::TargetsFirst,
        'h' => Way::LifeFirst,
        _ => return None,
    };
    sheet
        .ways()
        .contains(&way)
        .then_some(TriggerPress::Way(way))
}

/// Whether the frame was the sheet's.
///
/// The key events are read only where the sheet stands: whatever is read here
/// is read for everybody.
pub(super) fn trigger_keys(
    fired: Fired,
    keys: &ButtonInput<KeyCode>,
    typed: &mut MessageReader<KeyboardInput>,
    duel: &mut Duel,
) -> bool {
    if !sorting::stands(duel) || duel.browser.is_typing() || duel.game_menu {
        return false;
    }
    // Folded, the order is out of sight, and only the way back changes
    // anything.
    let folded = duel
        .trigger_sheet
        .as_ref()
        .is_some_and(|sheet| sheet.desk.folded);
    if fired.has(Action::UndoDraft) {
        if !folded {
            press(duel, TriggerPress::Undo { again: false });
        }
        return true;
    }
    // The one key that sends an order the plain one would not.
    if fired.has(Action::ConfirmTargetBatch) {
        if duel.own_press()
            && let Some(action) = super::committed_answer(duel)
        {
            duel.submit(action);
        }
        return true;
    }
    let command = keys.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let mut took = false;
    let pressed: Vec<Key> = typed
        .read()
        .filter(|event| event.state.is_pressed() && !event.repeat)
        .map(|event| event.logical_key.clone())
        .collect();
    for key in pressed {
        match key {
            Key::Character(said) if folded => {
                if !command && !alt && said.eq_ignore_ascii_case("x") {
                    press(duel, TriggerPress::Fold);
                    took = true;
                }
            }
            _ if folded => {}
            Key::Home => took |= to_place(duel, 0),
            Key::End => took |= to_place(duel, usize::MAX),
            Key::Character(said) => {
                let Some(said) = said.chars().next().map(|c| c.to_ascii_lowercase()) else {
                    continue;
                };
                if command && !alt && (said == 'y' || (said == 'z' && shift)) {
                    press(duel, TriggerPress::Undo { again: true });
                    took = true;
                } else if command || alt {
                    // Somebody else's chord.
                } else if let Some(digit) = said.to_digit(10) {
                    took |= digit_to_place(duel, digit as usize);
                } else if said == 'm' {
                    sorting::next_reach(duel);
                    took = true;
                } else if let Some(control) = duel
                    .trigger_sheet
                    .as_ref()
                    .and_then(|sheet| letter(sheet, said))
                {
                    press(duel, control);
                    took = true;
                }
            }
            _ => {}
        }
    }
    took
}

/// A digit names a place. Where the row stands on a place that a further
/// digit makes a real one, that is the place meant: `1` then `4` is fourteen.
fn digit_to_place(duel: &mut Duel, digit: usize) -> bool {
    let Some(rows) = sorting::runs(duel).map(|runs| runs.len()) else {
        return false;
    };
    let begun = duel
        .triggers
        .typed
        .take()
        .filter(|(_, since)| since.elapsed() < TYPING)
        .map_or(0, |(place, _)| place);
    let mut place = begun * 10 + digit;
    if place == 0 || place > rows {
        place = digit;
    }
    if place == 0 || place > rows {
        return true;
    }
    // Kept only while another digit could follow.
    duel.triggers.typed = (place * 10 <= rows).then(|| (place, Instant::now()));
    to_place(duel, place - 1);
    true
}

/// Puts the row taken up at this place, or the keyboard on the row there.
fn to_place(duel: &mut Duel, place: usize) -> bool {
    let held = duel
        .interaction
        .as_ref()
        .and_then(|i| i.arrangement().and_then(Arrangement::held));
    match held {
        Some(card) => sorting::place(duel, card, place),
        None => sorting::walk_to(duel, place),
    }
}
