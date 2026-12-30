//! The zone dialog: every pile the table cannot show, to be looked through or
//! to answer a question from (`docs/client.md` §"The zone dialog").
//!
//! What it shows and what a press means is decided in
//! [`baylee_client_core::browser`]; this draws it. It opens by itself for a
//! question that needs it ([`Browser::wanted`]) and by a press on a pile.
//!
//! A frame is cut into a head with the picture of the pile (`head`, `looks`),
//! the rail of piles (`rail`), the row of controls (`controls`), the list
//! (`groups`, `rows`, `tiles`), what is chosen (`chosen`) and the answers
//! (`footer`, or `thumb` on a phone). A few cards are shown as cards and the
//! dialog is no higher than they need (`few`); an order of cards lies in trays
//! (`arrange`) that a card is carried between (`drag`).
//!
//! `sync` draws all of it anew whenever something it is drawn from changed,
//! and never for the pointer: a hover is painted in place.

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
pub mod chips;
mod chosen;
mod compare;
mod controls;
pub mod drag;
mod few;
pub(super) mod figures;
mod footer;
mod grasp;
mod groups;
mod head;
pub mod helper;
mod keys;
mod light;
pub(super) mod looks;
mod marks;
mod measures;
mod notes;
pub(super) mod paper;
mod place;
pub mod presses;
mod rail;
mod reveal;
mod rows;
pub mod seen;
pub mod settle;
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
pub use chips::TrayAct;
pub use chosen::TrayTaken;
pub use footer::{TrayAll, TrayNoneBack, TrayUndo, answers_now};
pub use groups::TrayFold;
pub use helper::TrayHelp;
pub use keys::*;
#[allow(clippy::wildcard_imports)] // the dialog's own parts
use light::*;
pub use looks::ZonePictures;
#[allow(clippy::wildcard_imports)] // the dialog's own parts
use measures::*;
pub use place::*;
pub use presses::TraySend;
pub use rail::{TrayPile, TrayRail};
pub use reveal::*;
pub use rows::TrayStep;
pub use seen::{PilesSeen, remember_the_piles};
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
    include_str!("tray/chips.rs"),
    include_str!("tray/chosen.rs"),
    include_str!("tray/compare.rs"),
    include_str!("tray/controls.rs"),
    include_str!("tray/drag.rs"),
    include_str!("tray/few.rs"),
    include_str!("tray/figures.rs"),
    include_str!("tray/figures/gauges.rs"),
    include_str!("tray/figures/odds.rs"),
    include_str!("tray/footer.rs"),
    include_str!("tray/grasp.rs"),
    include_str!("tray/groups.rs"),
    include_str!("tray/head.rs"),
    include_str!("tray/paper.rs"),
    include_str!("tray/helper.rs"),
    include_str!("tray/keys.rs"),
    include_str!("tray/light.rs"),
    include_str!("tray/looks.rs"),
    include_str!("tray/marks.rs"),
    include_str!("tray/measures.rs"),
    include_str!("tray/notes.rs"),
    include_str!("tray/place.rs"),
    include_str!("tray/presses.rs"),
    include_str!("tray/rail.rs"),
    include_str!("tray/reveal.rs"),
    include_str!("tray/rows.rs"),
    include_str!("tray/seen.rs"),
    include_str!("tray/settle.rs"),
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

/// What pictures are drawn with.
struct Stores<'a, 'b, 'c> {
    textures: &'a mut CardTextures,
    cards: &'a mut Option<&'b mut UiCards<'c>>,
}

/// What every line of the list is drawn from, whichever shape it has.
#[derive(Clone, Copy)]
struct GridCtx<'a> {
    lang: Lang,
    browser: &'a Browser,
    interaction: Option<&'a baylee_client_core::Interaction>,
    view: &'a PlayerView,
    statics: &'a GameStatic,
    fonts: &'a UiFonts,
    assets: &'a AssetServer,
    faces: &'a FaceCtx<'a>,
    /// The width a line has, which is the list less its gutters.
    measure: f32,
    /// The air at the list's sides; a tray has its own.
    side: f32,
    /// The list answers a question.
    asked: bool,
    /// It takes more than one card.
    several: bool,
    /// How a handful of cards is laid out, where it is one.
    large: Option<baylee_client_core::browser::frame::Handful>,
    /// The card that searches, where cards it found before stand first.
    often: Option<&'a str>,
    /// Which rows' cards this seat is offered, and by whom ([`pile_reach`]).
    lit: &'a [(ObjectId, crate::Reach)],
    /// When each card came to its pile.
    came: &'a marks::Arrivals,
}
