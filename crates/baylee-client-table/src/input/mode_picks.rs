//! Answering a "choose one or more" chooser: a press ticks a mode, and one
//! press casts what is ticked ([`crate::modesheet`]).

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;
use crate::modesheet::{CastRow, ModeSheet};
use baylee_client_core::modepick::{MODE_CAST, Ticks, tick_of};

/// A press on one of the sheet's own rows, by the index its button carries:
/// a tick row's ([`baylee_client_core::modepick::MODE_TICK`] `+ mode`) or
/// the cast row's ([`MODE_CAST`]). Says whether the index was one of them;
/// every other index is an ordinary row and goes on as before.
pub(super) fn press_mode_row(duel: &mut Duel, index: usize) -> bool {
    if tick_of(index).is_none() && index != MODE_CAST {
        return false;
    }
    // A button drawn a frame before the chooser went answers nothing; it is
    // still one of this chooser's, so nothing else may read it as a row.
    if crate::modesheet::standing(duel).is_none() {
        return true;
    }
    if let Some(mode) = tick_of(index) {
        tick_mode(duel, mode);
        return true;
    }
    if index == MODE_CAST {
        cast_ticked(duel);
        return true;
    }
    false
}

/// Ticks mode `mode`, or takes its tick off. A mode no offered set holds
/// beside what is ticked is refused quietly: its row is drawn dim, and the
/// press leaves the sheet as it was.
pub fn tick_mode(duel: &mut Duel, mode: usize) {
    let Some(sheet) = crate::modesheet::standing(duel) else {
        return;
    };
    let cursor = sheet
        .rows
        .iter()
        .position(|row| *row == CastRow::Tick(mode))
        .unwrap_or(sheet.ticks.cursor);
    duel.mode_ticks = Ticks {
        card: Some(sheet.card),
        set: sheet.sets.toggle(sheet.ticks.set, mode),
        cursor,
    };
}

/// Casts what is ticked, through the door one row of the chooser always
/// went through: this client's own chooser remembers the set's kind and
/// arms the cast (`take_cast_row`), and the engine's own is answered with
/// the option that is the set. Ticks that are no offered set cast nothing.
pub fn cast_ticked(duel: &mut Duel) {
    let Some(sheet) = crate::modesheet::standing(duel) else {
        return;
    };
    let Some(at) = sheet.answer() else {
        return;
    };
    answer_way(duel, &sheet, at);
}

/// One option of the prompt, answered the way its chooser answers it.
fn answer_way(duel: &mut Duel, sheet: &ModeSheet, at: usize) {
    duel.mode_ticks = Ticks::default();
    if sheet.engine {
        pick_choice(duel, at);
    } else {
        take_cast_row(duel, at);
    }
}

/// What a press on row `row` does: a tick turns over, another way is taken,
/// and the cast row casts.
pub fn take_mode_sheet_row(duel: &mut Duel, row: usize) {
    let Some(sheet) = crate::modesheet::standing(duel) else {
        return;
    };
    match sheet.rows.get(row) {
        Some(CastRow::Tick(mode)) => tick_mode(duel, *mode),
        Some(CastRow::Way(at)) => answer_way(duel, &sheet, *at),
        Some(CastRow::Cast) => cast_ticked(duel),
        None => {}
    }
}

/// A digit on the sheet: the row it names. Says whether that row was a tick,
/// after which a further digit in the same frame is still the sheet's.
pub fn mode_sheet_digit(duel: &mut Duel, digit: u32) -> bool {
    let Some(sheet) = crate::modesheet::standing(duel) else {
        return false;
    };
    let Some(row) = sheet.row_of_digit(digit) else {
        return true;
    };
    let ticks = matches!(sheet.rows.get(row), Some(CastRow::Tick(_)));
    take_mode_sheet_row(duel, row);
    ticks
}

/// The keys of a standing "choose one or more" chooser. Returns whether it
/// consumed the frame.
///
/// The zone browser's sheet is the model, because it is the other surface
/// here that ticks: `Space` ticks the row the cursor is on and `Enter`
/// sends what is ticked (`docs/keyboard-map.md` §"The sheet a question
/// opened"). The cursor walks every row, the cast row included, so the
/// activate key and `Space` on it cast too. `Esc` puts this client's own
/// chooser away; the engine's own cannot be put away, and its `Esc` goes on
/// to the rest of the table.
pub fn mode_sheet_keys(fired: Fired, duel: &mut Duel) -> bool {
    let Some(sheet) = crate::modesheet::standing(duel) else {
        return false;
    };
    if fired.has(Action::Cancel) {
        if sheet.engine {
            return false;
        }
        duel.cast_menu = None;
        duel.mode_ticks = Ticks::default();
        return true;
    }
    let step = i32::from(fired.has(Action::CursorDown)) - i32::from(fired.has(Action::CursorUp))
        + i32::from(fired.has(Action::CursorRight))
        - i32::from(fired.has(Action::CursorLeft));
    if step != 0 {
        let len = i32::try_from(sheet.rows.len()).unwrap_or(1).max(1);
        let at = i32::try_from(sheet.cursor()).unwrap_or(0);
        duel.mode_ticks = Ticks {
            cursor: usize::try_from((at + step).rem_euclid(len)).unwrap_or(0),
            ..sheet.ticks
        };
        return true;
    }
    if fired.has(Action::Primary) {
        // Enter sends what is ticked. With nothing castable ticked it takes
        // a row of another way the cursor is on, and otherwise does
        // nothing — but holds the frame, so it never reaches the card the
        // pointer rests on behind the sheet.
        if sheet.answer().is_some() {
            cast_ticked(duel);
        } else if matches!(sheet.rows.get(sheet.cursor()), Some(CastRow::Way(_))) {
            take_mode_sheet_row(duel, sheet.cursor());
        }
        return true;
    }
    if fired.has(Action::Confirm) || fired.has(Action::ActivateCard) {
        take_mode_sheet_row(duel, sheet.cursor());
        return true;
    }
    false
}
