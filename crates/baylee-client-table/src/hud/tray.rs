//! The zone browser, drawn.
//!
//! Every zone a choice can reach that the table cannot show: the cards the
//! engine is *showing* this seat, the stack, and every graveyard, exile pile
//! and command zone at the table.
//!
//! It opens by itself for a choice that needs it ([`Browser::wanted`]) and by
//! hand from the table — a tap on the top card of a pile opens that pile —
//! and a click on one of its rows goes through exactly the same
//! `activate_card` a click on the table does.
//!
//! # Why it is a panel and not a sheet
//!
//! `docs/proposals/redesign-proposal.md` §1.3 draws the line: **parchment is a sheet
//! you read from, a panel is a place you work in.** This was parchment, and a
//! grid of ten card columns, on the argument that a graveyard is something a
//! player *reads*. It is not: §6 draws a checkbox, a tally and a Confirm, and
//! that is work. So it is a dark panel with a list in it — each row a
//! checkbox, a thumbnail, a name, the cost in pips, the type line and the
//! zone it is in — and the chosen row goes candle, not teal.
//!
//! # The list is the default, and the grid is a mode
//!
//! The grid used to be what the list *replaced*, and that was one argument
//! short. The half that was right: **choosing is reading.** A fetchland
//! offers the whole library, and the answer to "which of these ninety lands"
//! is in the type line and the cost, which are words — so the view a player
//! is dropped into grows *down*, where a hundred cards are, and says the
//! three things about a card that a search is actually read for. A grid
//! answers "show me more at once" by growing sideways, which buys nothing at
//! all for those three facts: they fit in one measure and everything past it
//! is blank.
//!
//! The half that was wrong: not every opening of this panel is a choice. A
//! player tapping their own graveyard to see what is in it is *browsing*, and
//! browsing a pile of cards is exactly what a grid is for — the owner asked
//! for it as *"wie auf einer Produktseite"* on 14.09.2026. So the sideways
//! axis is not refused, it is **chosen**: [`ViewMode`] is three shapes for
//! the same rows, the detailed list is the default because choosing is the
//! costlier half, and the grid is a click away for the half that is looking.
//!
//! What none of the three may do is ask for a different picture. Card art is
//! fetched at one size and one only; see [`TRAY_BIG_THUMB_W`] for the
//! arithmetic that bounds all three views to it.
//!
//! There was a strip of pile chips above the sheet doing the by-hand job,
//! drawing the local seat's graveyard, exile and command zone as counts. It is
//! gone: those three piles stand on the felt now with a real stack of cards on
//! them, and two drawings of one zone in two renderers is what the command
//! zone's own well already replaced once. The pile *is* the button.

#[allow(clippy::wildcard_imports)] // the HUD's own vocabulary
use super::*;
use crate::shellkit::phone;
use crate::ui_button::UiButton;
use baylee_client_core::browser::{BrowseRow, BrowseZone, Browser, Names, ViewMode, grid_across};
pub(in crate::hud) use controls::syntax_for_surface;
use spawn::{Drawing, Look, spawn_tray};

mod arrange;
pub mod bar;
mod carry;
mod chosen;
mod controls;
mod footer;
mod head;
mod keys;
mod light;
mod measures;
mod notes;
mod place;
mod rail;
mod reveal;
mod rows;
mod spawn;
pub mod spot;
pub mod stand;
mod sync;
#[cfg(test)]
mod tests;
mod text;
mod thumb;
mod tiles;
pub mod triggers;
mod veil;

pub use bar::{WaitingBar, breathe_the_bar, sync_the_bar};
pub use carry::*;
pub use chosen::TrayTaken;
pub use footer::{TrayAll, TrayNoneBack, TrayUndo, answers_now};
pub use keys::*;
#[allow(clippy::wildcard_imports)] // the dialog's own parts
use light::*;
#[allow(clippy::wildcard_imports)] // the dialog's own parts
use measures::*;
pub use place::*;
pub use rail::{TrayPile, TrayRail};
pub use reveal::*;
pub use stand::Stand;
pub use sync::*;
#[allow(clippy::wildcard_imports)] // the dialog's own parts
use text::*;
pub use veil::*;

/// The dialog's source, every file of it, for the tests that hold a rule
/// about all of it. `tests::the_source_is_every_file_of_the_dialog` keeps the
/// list whole.
#[cfg(test)]
pub(in crate::hud) const SOURCE: &str = concat!(
    include_str!("tray.rs"),
    include_str!("tray/arrange.rs"),
    include_str!("tray/bar.rs"),
    include_str!("tray/carry.rs"),
    include_str!("tray/chosen.rs"),
    include_str!("tray/controls.rs"),
    include_str!("tray/footer.rs"),
    include_str!("tray/head.rs"),
    include_str!("tray/keys.rs"),
    include_str!("tray/light.rs"),
    include_str!("tray/measures.rs"),
    include_str!("tray/notes.rs"),
    include_str!("tray/place.rs"),
    include_str!("tray/rail.rs"),
    include_str!("tray/reveal.rs"),
    include_str!("tray/rows.rs"),
    include_str!("tray/spawn.rs"),
    include_str!("tray/spot.rs"),
    include_str!("tray/stand.rs"),
    include_str!("tray/sync.rs"),
    include_str!("tray/text.rs"),
    include_str!("tray/thumb.rs"),
    include_str!("tray/tiles.rs"),
    include_str!("tray/triggers.rs"),
    include_str!("tray/veil.rs"),
);

/// What a grid needs that a row does not: the measure it shares out, and
/// whether the runs are headed.
///
/// A struct because [`spawn_grid`] would otherwise take eleven arguments, and
/// these four belong together — they are the answers to "how wide" and "how
/// many piles", which is the whole of what makes a grid different from a
/// list.
#[derive(Clone, Copy)]
struct GridCtx<'a> {
    browser: &'a Browser,
    interaction: Option<&'a baylee_client_core::Interaction>,
    view: &'a PlayerView,
    statics: &'a GameStatic,
    fonts: &'a UiFonts,
    /// The width the tiles share, which is the sheet less the list's gutters.
    measure: f32,
    /// Whether to head each pile's run with its name.
    headed: bool,
    /// What heads the cards a search found often before, where some stand
    /// first. The rest of the list is headed too then.
    often: Option<&'a str>,
    /// Which rows' cards this seat is offered, and by whom ([`pile_reach`]).
    lit: &'a [(ObjectId, crate::Reach)],
}
