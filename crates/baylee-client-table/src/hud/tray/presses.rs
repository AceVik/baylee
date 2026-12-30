//! A press on the dialog that outlives the drawing it began on.
//!
//! The dialog is drawn anew whenever what it shows changes, and the first
//! press on a row changes it already: the search box, which has the keyboard
//! from the moment the dialog opens, gives it up. The row under the pointer
//! is another entity by the time the button comes up, so no click would
//! arrive and the first card a player presses would not be taken
//! ([`crate::ui_button::know`]).
//!
//! A press belongs to its question all the same: when another one takes its
//! place, a press still held down is let go of ([`forget`]).

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::ui_button::know;

/// Sends the answer, as it stands on this dialog.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TraySend;

/// Names what every control of the dialog does.
pub(crate) fn install(app: &mut App) {
    let world = app.world_mut();
    know::<TrayCard>(world);
    know::<TrayTab>(world);
    know::<TrayPile>(world);
    know::<TrayTaken>(world);
    know::<TrayStep>(world);
    know::<TrayFold>(world);
    know::<TrayAct>(world);
    know::<TrayHelp>(world);
    know::<TraySort>(world);
    know::<TrayView>(world);
    know::<TrayFilter>(world);
    know::<TrayGear>(world);
    know::<TrayMinimise>(world);
    know::<TrayMaximise>(world);
    know::<TrayUndo>(world);
    know::<TrayAll>(world);
    know::<TrayNone>(world);
    know::<TrayNoneBack>(world);
    know::<TraySend>(world);
}

/// A press held down on what is drawn for a question that is over says
/// nothing to the next one, which may offer the same card.
pub(super) fn forget(commands: &mut Commands, panels: impl Iterator<Item = Entity>) {
    let panels: Vec<_> = panels.collect();
    commands.queue(move |world: &mut World| crate::ui_button::forget(world, &panels));
}
