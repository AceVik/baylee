//! The 2D overlay: everything a player reads rather than manipulates.
//!
//! It used to open with two bands across the top of the window — a strip of
//! seat tabs and a twelve-step phase rail under it, a hundred and ten pixels
//! of every screen, in every game. Both are gone. What they said is drawn on
//! the table now, once per seat, on the shelf at the front of that seat's own
//! mat: [`seatbar`] is the whole of it, and `docs/client/bar.md` §"Every
//! seat's bar" is normative. The camera got those hundred and ten pixels
//! back, which is what [`crate::table::Canvas`] spends on cards.
//!
//! What is left up here belongs to the window rather than to a seat:
//!
//! - **Right** — the stack, drawn as cards, in a corner that is its own: the
//!   two controls that end a game were a row of pills above it and are on the
//!   shelf's right-hand column now (AX §4.3).
//! - **The middle** — the prompt slip, the zone browser, the hover preview.
//! - **Bottom** — the hand zone: card images, overlapping but never less
//!   than 30% visible, horizontally scrollable when even that overflows,
//!   with a large hover tooltip for reading a card.
//!
//! The overlay is retained-UI: it is rebuilt only when something it shows
//! actually changed (snapshot, prompt, hover, selection, orders). The seat
//! bars are a **second** retained tree with a revision of their own, because
//! [`HudRevision`] counts the hover and a bar that was rebuilt on every
//! pointer move would be rebuilt some hundreds of times a turn.

use baylee_client_core::i18n::{Lang, Phrase, seat_name};

use crate::Duel;
use crate::ambience::Feel;
use crate::cardmat::{CardLook, CardUiMaterial, UiCardMaterials, UiCards, finish_of};
use crate::textures::CardTextures;
use baylee_client_core::automation::{AutoPilot, RailRow};
use baylee_client_core::browser::Placement;
use baylee_client_core::card_face::CardFace;
use baylee_client_core::images::{ArtSize, FinishTreatment, ImageKey};
use baylee_client_core::interaction::CombatFocus;
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_view::{GameStatic, PlayerView};
use bevy::prelude::*;

// The faces and text fonts live in the kit, below the lobby and the table.
pub use baylee_client_kit::fonts::{
    INK_WEIGHT, SERIF_SCALE, UI_SCALE, bleed, icon_tf, table_icon_tf, tf, tf_bold, tf_italic,
    tf_serif, tf_serif_italic,
};
pub use baylee_client_kit::fonts::{UiFonts, setup_fonts};

pub(crate) mod scripts;

// Font Awesome glyph codepoints used across the overlay (fa-solid-900).
pub use baylee_client_kit::glyph;

/// Root of the overlay.
#[derive(Component)]
pub struct HudRoot;

/// A hand card on the overlay: the 2D counterpart of [`crate::table::CardVisual`],
/// so clicks and hover treat hand and battlefield the same way.
#[derive(Component)]
pub struct HandCardVisual {
    /// The object the card represents and that input reports.
    pub object: ObjectId,
}

/// A card that is actually standing in the player's own hand row.
///
/// [`HandCardVisual`] is deliberately wider than that — it means "a card the
/// HUD draws rather than the felt", and the stack panel puts it on every row
/// so a spell on the stack hovers, previews and answers a click like any
/// other card. That is
/// right for hover and for clicks and wrong for anything that *writes* to the
/// node: [`crate::touch::settle`] sets a card's `top`, and with only the
/// wider component to go on it set the stack slots' too, for as long as a
/// card cast out of the hand still had a touch left to spend. So the row says
/// that it is the row, and the two questions stop being one.
#[derive(Component)]
pub struct HandRowCard;

/// A whole row of the stack panel, standing for the object drawn on it.
///
/// The same shape as [`HandRowCard`] and for the same reason, one surface
/// along. The row carries [`HandCardVisual`] so that a click anywhere on it
/// — the picture, the name, the printed sentence — is a click on the spell
/// it draws, and this says *which* node is the row. `devctl`'s
/// `/state.cards` reads it to report the stack as a third zone beside the
/// table and the hand: a driver that cannot find a stack object on screen
/// cannot answer a `ChooseTargets` that names one.
#[derive(Component)]
pub struct StackRowCard;

/// A seat's bar: click inspects that seat's board.
///
/// It was a tab in a strip along the top of the window and is the bar on that
/// seat's own mat now. The component outlived the tab because what it says is
/// "this is seat N, and a click here is about seat N" — which is true of a
/// bar written on a seat's ground more plainly than it ever was of a tab in a
/// row of tabs.
#[derive(Component)]
pub struct PlayerTab {
    /// The seat this bar represents.
    pub player: PlayerId,
}

/// The step the table shows, held a while per step so a person can follow
/// the turn going round (`client-core::phasepace`, owner 29.10.2026). The
/// seat bars are built from it rather than from the view's step
/// ([`seatbar::sync_seat_bars`]).
#[derive(Resource, Default, Debug)]
pub struct StepPace(pub baylee_client_core::phasepace::PhasePace);

/// The seat the table shows the game waiting on, settled so a pass that is
/// over within a few frames is never drawn (`client-core::phasepace`'s
/// `WaitPace`, owner 09.12.2026). The mats, their glow, the dial's priority
/// hand and the chips' and plates' teal line follow it rather than the
/// view's `awaiting` ([`rail::pace_the_wait`], [`rail::shows_awaited`]).
#[derive(Resource, Default, Debug)]
pub struct WaitPace(pub baylee_client_core::phasepace::WaitPace);

/// The light on every step tile of every bar, by seat and step, kept across
/// the bars' rebuilds so it can fade from the step the table left onto the
/// one it shows instead of cutting ([`rail::glow_the_steps`]).
#[derive(Resource, Default, Debug)]
pub struct StepLights {
    lit: std::collections::BTreeMap<(baylee_core::ids::PlayerId, RailRow), f32>,
    /// Smooth under-tick brightness (0..1) for the active seat's non-priority
    /// steps (`Untap`, `Cleanup`), eased alongside `lit`.
    gold_tick: std::collections::BTreeMap<(baylee_core::ids::PlayerId, RailRow), f32>,
    /// Smooth under-tick brightness (0..1) for inactive seats' mirror step.
    brass_tick: std::collections::BTreeMap<(baylee_core::ids::PlayerId, RailRow), f32>,
    /// Smooth active-seat highlight (0..1) easing caption and name ink across
    /// turn handoffs without tearing down the seat bars.
    active_seat: std::collections::BTreeMap<baylee_core::ids::PlayerId, f32>,
}

/// A step tile that wears the step light: its seat and step, and the frame
/// it was built with, which it wears again when the light has gone.
#[derive(Component, Clone, Copy, Debug)]
pub struct StepGlow {
    /// The bar's seat.
    pub player: baylee_core::ids::PlayerId,
    /// The tile's step.
    pub row: RailRow,
    /// The tile's own border (a standing order's frame, or none).
    pub frame: Color,
}

/// The gold under a step tile's glyph, by the tile's seat and step: as lit
/// as the step light on it ([`rail::glow_the_steps`]).
#[derive(Component, Clone, Copy, Debug)]
pub struct StepFill(pub (baylee_core::ids::PlayerId, RailRow));

/// Ink on a step tile (its glyph, label, stop accent): `rest` off the gold,
/// eased to the ink that reads on the gold as the step light comes on.
#[derive(Component, Clone, Copy, Debug)]
pub struct StepInk {
    /// The tile's seat and step.
    pub key: (baylee_core::ids::PlayerId, RailRow),
    /// What it wears with no light on it.
    pub rest: Color,
}

/// The under-tick beneath a step tile, eased smoothly for non-priority active
/// steps (`Untap`, `Cleanup`) and inactive seats' mirror step so stepping
/// through a turn never needs to despawn and respawn the tiles.
#[derive(Component, Clone, Copy, Debug)]
pub struct StepTick {
    /// The bar's seat.
    pub player: baylee_core::ids::PlayerId,
    /// The tile's step.
    pub row: RailRow,
    /// Whether this step grants priority (non-live tiles use gold when active).
    pub live: bool,
}

/// The block that says whether it is day or night, and which designation it
/// was built for.
///
/// **Nothing spawns one outside a test.** It stood in the rail's head and
/// the bar was to carry it on the hinge; the hinge-light is not written yet,
/// so [`rail::flash_the_designation`] runs over an empty query and its tests
/// spawn the marker by hand.
///
/// The value is carried on the component rather than read back out of the
/// view, because the flash that marks a change has to be anchored to the
/// *change* and the HUD tree is rebuilt on every hover: a light that eased
/// from zero at spawn would fire again every time the pointer crossed a
/// card (which is also why the step light is kept by seat and step in
/// [`StepLights`], off the tiles). [`rail::flash_the_designation`] keeps
/// the last value it saw beside the clock and compares.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct Designation(pub baylee_view::DayNight);

/// A button that does something to the game rather than answering a question.
///
/// It began as the pair of pills in the window's top-right corner and every
/// one of them is on the shelf now: the armed row's two buttons, "resolve the
/// stack", the way out of a hold, and the pair itself. What the component
/// says is what it always said — this control's press goes to
/// `input::menu_click` — and where it is drawn is the caller's business.
#[derive(Component)]
#[require(crate::ui_button::Reachable)]
pub struct MenuButton {
    /// What the button does.
    pub action: MenuAction,
}

/// What a menu button does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuAction {
    /// Share a hand or answer a request through the host.
    ShareHand(baylee_view::SeatSetting),
    /// Open or close this duel's independent run equipment drawer.
    ToggleTowerItems,
    /// Inspect the ordinary legal ability choices for an owned run source.
    UseTowerItem(ObjectId),
    /// Set presentation order without sending an engine action.
    SortHand(crate::hand_order::HandOrder),
    /// Move the hand by a page in either direction.
    ScrollHand(i8),
    /// Open the game menu, or shut it again.
    ///
    /// The burger at the shelf's right end. It is a *toggle* and not two
    /// actions, because the button is in the same place either way and a
    /// player who pressed it to open will press it to close.
    ToggleGameMenu,
    /// Open or dismiss the temporary-action sheet.
    ToggleGrantedActions,
    /// Read the face-up plane and the last three rolls.
    TogglePlane,
    /// Take the displayed offer only while its price and source still match.
    RollPlanarDie(ObjectId, u32),
    /// Select an exact temporary offer, without paying.
    PickGranted(baylee_core::ids::GrantedActionId),
    /// Confirm one selected temporary action.
    ConfirmGranted,
    /// Open the game log, or shut it again (#262): the scroll on the tray,
    /// the cross on the panel's head, and `L`.
    ToggleLog,
    /// Open the chat window on its last chat tab, or shut it (the beta.8
    /// chat window design §4.1): the bubble in the tray.
    ToggleChat,
    /// Open the AI log, or shut it again.
    ToggleAiLog,
    /// Decline a payment window: pass it without paying. The pay button is
    /// the prompt's confirm ([`crate::Duel::confirm_payment`]).
    DeclinePayment,
    /// Take back every tap staged in a payment window
    /// ([`crate::Duel::unstage_all`]); nothing was sent, so nothing else
    /// changes.
    UnstagePayment,
    /// Switch the armed deed's n-th Phyrexian symbol between its mana and
    /// 2 life ([`crate::Duel::switch_life`]); nothing is sent.
    PayLife(u8),
    /// Take back the spell being cast (`Duel::cancel_cast`): the shelf's
    /// last answer while the view names one, and `Esc`'s last rung.
    CancelCast,
    /// Open the list of everything remembered (`crate::recall`), in the
    /// game menu.
    Remembered,
    /// Open the report form (#309), from the game menu.
    Report,
    /// Stand the settings over the table (report of 30.10.2026), from the
    /// game menu: the lobby draws them (`lobby::table_settings`); a client
    /// seated straight into its game has no lobby, and its row is dead.
    Settings,
    /// Open the arrangement menu (DESIGN-v8 §2.4): the game menu's row, and
    /// on a phone the switcher's only door.
    ArrangementMenu,
    /// Leave the game (sends the engine's own concession).
    Concede,
    /// Get up from a running table without conceding (report 33): the
    /// house plays the chair on from here, as for a client that quit
    /// (`POST /lobby/depart`), and the table closes. Two presses, like the
    /// concession; offline the game this client hosts ends with it.
    LeaveGame,
    /// Keep this eliminated seat's read-only feed until the table ends.
    KeepWatching,
    /// Offer a draw: every other player still in the game has to accept
    /// (CR 104.4i).
    OfferDraw,
    /// Cancel a running priority hold, so the seat is asked again.
    ///
    /// Only ever drawn while one is running.
    ReleaseHold,
    /// Fold the question's sheet to its pill, or open it again.
    FoldDecision,
    /// Show one letter group of the creature-type chooser's full list
    /// (`typechooser::GROUPS`), emptying what was typed.
    TypeGroup(u8),
    /// Open the name chooser's filter builder, or shut it again: the gear in
    /// its box, as the deck builder's and the zone dialog's.
    NameFilters,
    /// Hold priority until the stack is empty: `PriorityHold::UntilStackEmpty`,
    /// the same thing `Action::HoldForStack` sends and by the same road.
    ///
    /// The one of the two holds that has a button, and [`ReleaseHold`] used to
    /// say there was none. The other is F7's `UntilEndOfTurn`, which asks again
    /// at every trigger — so it answers no question and is a setting rather
    /// than a reply. This one, on a stack that is not empty, *is* an answer to
    /// the question standing above it ("do you want to respond to that?"): no,
    /// to none of it. Which is why it stands in the row of answers and why it
    /// is drawn only while there is a stack to resolve — on an empty one it
    /// would be a button promising to do nothing.
    ///
    /// [`ReleaseHold`]: MenuAction::ReleaseHold
    HoldForStack,
    /// Send the armed deed (`crate::Armed`).
    SendArmed,
    /// Put away the cards another seat revealed (`hud::revealed`): its
    /// close cross or its foot's button, as `Esc` does. The next waiting
    /// reveal stands up.
    DismissReveal,
    /// Fold the reveal's sheet to its pill, or open it again.
    FoldReveal,
    /// A local action on the reveal sheet or a notebook page.
    Reveal(baylee_client_core::reveals::Action),
    /// An administrator's switch: the table as a spectator sees it, or back
    /// (`crate::administrator`).
    AsASpectator,
    /// Open a library or a sideboard an administrator is shown, or shut it.
    OpenHidden(baylee_client_core::BrowseZone),
    /// Show the map of the dungeon this player is in (`hud::dungeonmap`).
    ShowDungeon(PlayerId),
    /// Put that map away, as `Esc` does.
    CloseDungeon,
    /// Say what this room of the map standing does: a tap's hover.
    ReadRoom(u8),
    /// Put it back with nothing on the wire.
    ///
    /// Both of these are `MenuButton`s rather than a component of their own
    /// because `pointer` is already at Bevy's system-parameter limit, and a
    /// button is a button: what distinguishes them is what they do, which is
    /// exactly what this enum is for.
    CancelArmed,
}

/// The card preview's resize handle (bottom-right corner).
#[derive(Component)]
pub struct PreviewResize;

/// An answer button under the prompt headline.
#[derive(Component)]
#[require(crate::ui_button::Reachable)]
pub struct PromptButton {
    /// Exact decision context whose confirmation this button represents.
    pub decision_id: Option<baylee_client_core::interaction::DecisionId>,
    /// Which answer the button sends.
    pub action: PromptAction,
}

impl PromptButton {
    /// A stale confirmation must never answer a different decision context.
    pub fn matches_decision_id(
        &self,
        current: Option<baylee_client_core::interaction::DecisionId>,
    ) -> bool {
        self.action != PromptAction::Confirm || self.decision_id == current
    }
}

/// One offered ability, in the chooser under the prompt.
///
/// Carries the position rather than the action itself, because the list is
/// rebuilt from `LegalActions` when the button is pressed: a bar that was
/// drawn a frame ago must not be able to send an ability the engine has since
/// stopped offering.
#[derive(Component)]
#[require(crate::ui_button::Reachable)]
pub struct AbilityButton {
    /// Position in the list [`crate::abilities::options`] returns.
    pub index: usize,
}

/// One row of an indexed choice, in the chooser under the prompt.
///
/// Position, not the answer itself, for the same reason [`AbilityButton`]
/// carries one: the list is rebuilt from the *current* prompt when the button
/// is pressed, so a bar drawn a frame ago cannot answer a question the engine
/// has since replaced.
#[derive(Component)]
#[require(crate::ui_button::Reachable)]
pub struct ChoiceButton {
    /// Exact damage decision represented by this rendered row.
    pub decision_id: Option<baylee_client_core::interaction::DecisionId>,
    /// Position in the list [`crate::choices::options`] returns.
    pub index: usize,
}

/// A legal card offered by a choice row, for preview and battlefield focus.
#[derive(Component)]
pub struct ChoicePreview {
    /// The public object named by this row.
    pub object: ObjectId,
}

/// What a prompt button answers.
///
/// Defined in `client-core` and named here, because
/// [`baylee_client_core::ledge::shortcut_for`] is the bridge from an answer
/// to the key that sends it, and a keymap is `prefs`' business. The component
/// it rides on stays a renderer thing; the enum is a fact about the question.
pub use baylee_client_core::ledge::PromptAction;

/// One card in the zone browser.
///
/// Carries the object, not an index: a tray row is a card, and a click on a
/// card means exactly what a click on the same card on the table means —
/// which is the whole reason the browser exists rather than a second way of
/// answering choices.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayCard {
    /// The object this row stands for.
    pub object: ObjectId,
}

/// A zone tab in the browser. `None` is the "all zones" tab.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayTab {
    /// The zone this tab shows.
    pub zone: Option<baylee_client_core::browser::BrowseZone>,
}

/// The dialog's rightmost button: it puts a question aside behind its bar, and
/// shuts what the player opened to look at. Nothing chosen is lost by either
/// (`docs/client/zones.md` §"While a question waits").
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayMinimise;

/// The sheet's other size button: out to the whole band, and back again.
///
/// It stands beside [`TrayMinimise`] because the owner asked for it there —
/// *"Der maximieren Button wandert neben den minimieren Button"* (19.09.2026)
/// — and *wandert* is the word: this is a move, not a new control. The
/// gesture existed, hidden, as the resize corner's second job, fired by a
/// press and release that travelled less than `input::tray_drag`'s `TAP_SLOP`
/// between them. Nothing on the sheet said so, and the corner's own comment
/// argued from a mark ("the corner draws a ⤢ — so it is read as a maximise
/// button and has to be one") that has now moved onto a button that *is* one.
///
/// Unlike its neighbour it needs no `PointerClick` workaround. The corner
/// could not use one because a resize ends over the corner — the corner
/// travels under the hand — so every drag would have fired it; a button in
/// the head does not move.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayMaximise;

/// The browser's sheet itself — the node a drag or a resize writes to.
///
/// Marked so that `crate::input::tray_drag` can find one node per frame and
/// move it *without* going through [`HudRevision`]. The overlay is a retained
/// tree rebuilt from scratch whenever the revision changes, and rebuilding
/// two hundred nodes for every pixel of a drag would make the sheet
/// unusable — the same reason the deckbuilder's hover preview is not part of
/// its list.
#[derive(Component)]
pub struct TrayPanel;

/// The band the sheet is placed in: the dialog's outermost node, and the one
/// that is actually a child of [`HudRoot`].
///
/// A second marker rather than moving [`TrayPanel`] outwards, because the two
/// nodes answer two questions. `TrayPanel` is the rectangle a drag writes and
/// has to be the sheet itself; this is what [`OverlayTree`] passes over and
/// [`TrayTree`] tears down, and a sweep that named the inner one would despawn
/// the band and take the sheet with it — which is exactly what it did for one
/// test run.
#[derive(Component)]
pub struct TrayBand;

/// The zone dialog's own veil, as opposed to any other.
///
/// [`TableVeil`] is what `tray::dim_the_table` paints and there are two
/// surfaces wearing it: this dialog's, and the one `hud::finish` puts under
/// the end screen. They are painted by one system on purpose — two fades over
/// one table could disagree — but they are *owned* by two, and until this
/// marker existed the dialog's teardown could not tell them apart. It
/// despawned every `TableVeil` there was, which is a finished game losing its
/// darkening to a rebuild of a dialog nobody had open.
///
/// It became load-bearing rather than merely tidy when the sheet gained a way
/// out: the veil now has to *outlive* the browser being shut, so that it can
/// fade while the sheet flies to the tray, and "the one to keep standing" and
/// "every veil on the screen" must not be the same query.
#[derive(Component)]
pub struct TrayVeil;

/// The sheet's title row: what a drag takes hold of.
///
/// The header and not a separate grip glyph, which is the convention every
/// window in every desktop follows and therefore needs no explaining. The
/// title text keeps `Pickable::IGNORE`, so the whole row minus the close
/// button is the handle.
#[derive(Component)]
pub struct TrayGrip;

/// The sheet's resize corner.
#[derive(Component)]
pub struct TrayResize;

/// Which of the two a pointer is holding.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrayDragKind {
    /// The header: the sheet moves.
    Move,
    /// The corner: the sheet grows and shrinks.
    Resize,
}

/// A pointer holding the sheet: what it took hold of, where it started and
/// where it was on the frame before.
///
/// `origin` is what separates a *drag* on the corner from a *click* on it,
/// and it has to be recorded rather than derived: a resize ends with the
/// pointer still over the corner, because the corner travelled with the hand,
/// so the release alone says nothing about whether anything moved.
#[derive(Clone, Copy, Debug)]
pub struct TrayDrag {
    /// The control under the press.
    pub kind: TrayDragKind,
    /// Where the pointer went down.
    pub origin: Vec2,
    /// Where it was on the frame before this one.
    pub last: Vec2,
}

/// The browser's filter box.
///
/// A `Button` because it is a field a player *gives* the keyboard to: a box
/// that swallowed every keystroke while the panel merely stood open would be
/// the end of playing with the graveyard visible.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayFilter;

/// The cogwheel inside the browser's filter box.
///
/// Its own marker and not a [`crate::filterui::FilterAct`], because it is not
/// an act *of* the builder: it is what opens and shuts one. The builder's own
/// buttons all carry the model's vocabulary and this carries none, which is
/// the line between "the panel exists" and "the panel says".
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayGear;

/// The end of one pile of an arrangement, while a card is held that could
/// go there: a tap puts it last in that pile.
///
/// It carries the row rather than a pile index, because the cards not yet
/// placed are a row too and a held card may be put back among them.
#[derive(Component)]
pub struct ArrangeSlot(pub baylee_client_core::arrange::Row);

/// The plate one pile of an arrangement lies on, whether it has room for the
/// held card or not.
#[derive(Component)]
pub struct ArrangeTray(pub baylee_client_core::arrange::Row);

/// The browser's sort control.
///
/// One button rather than a menu, because four keys and a direction is not a
/// menu's worth: a click steps to the next key, and the arrow beside it turns
/// the current one round.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TraySort {
    /// `true` for the arrow that reverses, `false` for the key itself.
    pub reverse: bool,
}

/// One of the browser's three view buttons.
///
/// Three buttons and not one that cycles, which is where this differs from
/// the sort key beside it: a sort key is a ring of four *equivalent* answers
/// and the button can say which one is current, but a view is a shape the
/// player is looking at, and a control that has to be pressed twice to get
/// back to the list would be asking them to guess what the next press does.
/// Three marks, one lit — the current one is visible without pressing
/// anything.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayView {
    /// The mode this button selects.
    pub mode: baylee_client_core::browser::ViewMode,
}

/// The "none of them" button, drawn only when the question's minimum is zero.
///
/// Not a [`PromptAction::Confirm`] button with different words, though that
/// is what it *sends*: Confirm sends the answer that is assembled and this
/// one sends the **empty** answer, clearing the selection first so a player
/// who ticked a card and then changed their mind does not have that card sent
/// under it (`docs/history/2026-12-30-proposals/redesign-proposal.md` §6).
///
/// It was `TrayCancel`, under a button reading "Cancel", and both were wrong
/// the same way: there is no cancel on the wire, so this button *answers the
/// question* and the game moves on. A player who read it as a way out had
/// already spent the choice. The word is [`Phrase::BrowseNone`] now and the
/// type is named for what it does, because the next reader of this file is
/// exactly the person the old name would have fooled.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayNone;

/// The veil over the table, behind a dialog that holds the whole answer.
///
/// It is a child of [`HudRoot`] and therefore part of the retained tree, so it
/// is torn down and rebuilt with everything else — which is why how far it has
/// risen is kept in [`Veil`] and not on this node. Marked here so
/// [`tray::dim_the_table`] can find it on the frames between two rebuilds.
#[derive(Component)]
pub struct TableVeil;

/// How far the veil has risen, `0.0` to `1.0` of [`palette::VEIL`]'s alpha.
///
/// A resource and not a field of the node, because the node does not survive a
/// rebuild and a question is answered *through* rebuilds: every tick of a
/// checkbox changes [`HudRevision`], and a fade that started again at each of
/// them would be a table that flickered while a player chose a card.
///
/// There is only ever one veil, so one number is the whole state.
#[derive(Resource, Default)]
pub struct Veil {
    /// The eased fraction.
    pub lit: f32,
}

/// The scrolling strip inside the hand zone.
#[derive(Component)]
pub struct HandStrip;

/// Hand card geometry: the size every hand card renders at.
///
/// It was 110, and the owner asked for a hand of slightly less height. A hand
/// card keeps 63:88, so height is not a number this file has — it is the
/// width, seen the other way round, and 110 → 92 is 25.1 pixels off the
/// bottom of the window. That is what pays for [`hand::LEDGE_H`]: the zone is
/// 1.9 px taller than the bar it replaces, which the camera cannot see.
///
/// Not 84. The card's printed name is rastered across this width (`face.rs`),
/// and under about 88 px it falls below the legibility floor the preview card
/// is held to — a hand of cards nobody can read is not a smaller hand.
pub const HAND_CARD_W: f32 = 92.0;
/// Height, keeping the 63:88 card aspect.
pub const HAND_CARD_H: f32 = HAND_CARD_W * 88.0 / 63.0;
/// The fraction of a card that must stay visible when cards overlap.
const MIN_VISIBLE: f32 = 0.65;

/// How much of the window the hand may not lay itself out in.
///
/// It is written as the zone's padding and read by [`hand_available`], and
/// those are two different facts about it — because the padding moves
/// **nothing**. The strip is an absolutely-positioned child, and taffy lays
/// one of those out against the padding *box*, which is the border box less
/// the border and has no padding taken off it. What actually holds the row
/// off the window's edges is [`HAND_STRIP_INSET`] on one side and the
/// layout's centring `lead` on the other, and they balance because `lead` is
/// computed from a width this has already been subtracted from.
///
/// So: a term in the row's **width**, never a term in a card's **position**.
/// It was both for as long as it existed, which put the hover preview ten
/// pixels to the right of its own card — see `hand::hand_card_x`.
pub const HAND_BAR_PAD: f32 = 10.0;

/// Where the strip's own left edge sits inside that padding box.
///
/// The margin the scroll system writes is this plus the layout's `lead`,
/// less the scroll offset. It is a named constant because it was written out
/// as a bare `10.0` in three places and read as the same ten pixels in only
/// two of them.
pub const HAND_STRIP_INSET: f32 = 10.0;

/// How wide the hand may lay itself out: the window less the bar's padding.
///
/// One function because two callers answered it differently, and the
/// disagreement was visible. The overlay took 110 pixels off the right-hand
/// end for a commander zone and the per-frame scroll system did not, so a
/// seat with a commander had its row spawned centred in one width and
/// re-centred in a wider one on the very next frame — half the zone,
/// sideways and back, on every rebuild. The hover is part of
/// [`HudRevision`], so a pointer crossing the hand rebuilt it continuously
/// and the row shook rather than jumped.
///
/// Neither of them should have been subtracting it. The commander zone was
/// drawn in this bar once and is not any more: it is a public zone (CR
/// 903.6) and it stands beside the mat on the table with the graveyard and
/// the exile pile. The reservation outlived the thing it was reserving for,
/// which is why the hand of a commander deck was laid out around a hole
/// nothing has occupied for some time.
///
/// `beside` is what stands to the right of a phone's hand
/// ([`hand_beside`]).
#[must_use]
pub fn hand_available(window_w: f32, beside: f32) -> f32 {
    (window_w - 2.0 * HAND_BAR_PAD - beside).max(0.0)
}

/// What the hand leaves free at its right end: the column of a phone's hand
/// that peeks.
#[must_use]
pub fn hand_beside(duel: &Duel) -> f32 {
    if duel.hand_keeps > 0.0 {
        PHONE_DOORS
    } else {
        0.0
    }
}

/// How the hand zone lays out `count` cards of `card_w` width in
/// `available_w` pixels: the distance between card starts, the total
/// content width, and whether scrolling is required.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandLayout {
    // A–Z plus # is the largest grouping: 27 groups, hence 26 gaps.
    group_starts: [usize; 26],
    group_gap: f32,
    /// Distance between the left edges of neighboring cards.
    pub step: f32,
    /// Total width of the laid-out cards.
    pub content_width: f32,
    /// How far in from the left edge the first card starts.
    ///
    /// Half of whatever the cards did not use, so a hand stands in the middle
    /// of the bar rather than against its left edge. Zero as soon as the hand
    /// fills the bar, which is also when it starts scrolling: a scroll offset
    /// measured from a moving origin would drift.
    pub lead: f32,
    /// Whether the content overflows and must scroll.
    pub scrollable: bool,
}

/// The hand layout rule: fully visible and evenly spread while that fits;
/// overlapping with at least [`MIN_VISIBLE`] of every card showing when it
/// does not; scrollable when even the minimum overlap overflows.
#[must_use]
pub fn hand_layout(count: usize, card_w: f32, available_w: f32) -> HandLayout {
    if count == 0 {
        return HandLayout {
            group_starts: [usize::MAX; 26],
            group_gap: 0.0,
            step: card_w,
            content_width: 0.0,
            lead: 0.0,
            scrollable: false,
        };
    }
    let natural = count as f32 * card_w;
    if natural <= available_w {
        // Even spread: cards fully visible, spare space becomes gaps — up to
        // a point. The step is capped at a card and a little air, because a
        // two-card hand spread across a whole monitor is two cards a player
        // has to look for. What the cap leaves over is what `lead` centres.
        let step = if count > 1 {
            ((available_w - card_w) / (count - 1) as f32).min(card_w + 8.0)
        } else {
            card_w
        };
        let content_width = (count - 1) as f32 * step + card_w;
        return HandLayout {
            group_starts: [usize::MAX; 26],
            group_gap: 0.0,
            step,
            content_width,
            lead: (available_w - content_width).max(0.0) * 0.5,
            scrollable: false,
        };
    }
    let step = ((available_w - card_w) / (count - 1) as f32).max(card_w * MIN_VISIBLE);
    let content_width = (count - 1) as f32 * step + card_w;
    HandLayout {
        group_starts: [usize::MAX; 26],
        group_gap: 0.0,
        step,
        content_width,
        // A hand this wide has no spare room to share out, and a scroll
        // offset measured from a moving origin would drift as cards are
        // played.
        lead: (available_w - content_width).max(0.0) * 0.5,
        scrollable: content_width > available_w,
    }
}

impl HandLayout {
    pub(super) fn start(self, index: usize) -> f32 {
        index as f32 * self.step
            + self
                .group_starts
                .iter()
                .filter(|&&start| start <= index)
                .count() as f32
                * self.group_gap
    }
}

pub(super) fn grouped_hand_layout(
    count: usize,
    available: f32,
    groups: &[crate::hand_order::HandGroup],
) -> HandLayout {
    let gaps = groups.len().saturating_sub(1).min(26);
    let mut layout = hand_layout(
        count,
        HAND_CARD_W,
        (available - gaps as f32 * 20.0).max(0.0),
    );
    layout.group_gap = (HAND_CARD_W - layout.step).max(0.0) + 20.0;
    for (dest, group) in layout.group_starts.iter_mut().zip(groups.iter().skip(1)) {
        *dest = group.start;
    }
    layout.content_width += gaps as f32 * layout.group_gap;
    layout.lead = (available - layout.content_width).max(0.0) * 0.5;
    layout.scrollable = layout.content_width > available;
    layout
}

/// Everything about the zone browser that the drawn panel depends on.
///
/// Its own struct and not a tuple in [`HudRevision`], because it was a tuple
/// and two of these six were missing from it. The panel is a **retained**
/// tree: nothing in the browser reaches the screen except by appearing here
/// and being found to have changed, so a field left out is a control that
/// silently does nothing. The sort key and its direction were left out, and
/// clicking either button changed the order of a list that was never redrawn.
///
/// Named fields are the whole point — an omission from a list of names is
/// visible where an omission from `(bool, Option<_>, String, bool)` is not.
///
/// It sat in [`HudRevision`] until the dialog got a retained tree of its own;
/// it is [`tray::TrayRevision`]'s now, and the browser reaches `sync_overlay`
/// nowhere else at all.
/// Who the zone sheet belongs to, which is one question and not two bools.
///
/// `open` and `for_choice` were separate fields here, and that made
/// `(open: false, for_choice: true)` a value the gate could hold and compare:
/// a shut sheet that a question owns, which is not a state a [`Browser`] can
/// be in. It was merely *unreachable* rather than impossible — `for_choice`
/// answers false while the browser is shut — and a revision gate is exactly
/// where an unreachable value survives longest, because nothing draws it and
/// so nothing would ever have said so.
///
/// [`Browser`]: baylee_client_core::browser::Browser
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum SheetOwner {
    /// Nobody: the sheet is not on screen.
    #[default]
    Shut,
    /// The player, who opened it and may move it, resize it and put it away.
    ByHand,
    /// A question, which owns it until it is answered: the dialog has a foot
    /// then, and is put aside instead of shut. One that changed hands without
    /// this in the gate would keep the other's controls.
    ForChoice,
}

impl SheetOwner {
    /// Read off the model, which is the only place the answer lives.
    fn of(browser: &baylee_client_core::browser::Browser) -> Self {
        if !browser.is_open() {
            Self::Shut
        } else if browser.for_choice() {
            Self::ForChoice
        } else {
            Self::ByHand
        }
    }

    /// Whether the sheet stands at all. Opened by a choice arriving and by a
    /// tap on the top card of a pile, neither of which need be a new
    /// snapshot.
    const fn open(self) -> bool {
        !matches!(self, Self::Shut)
    }

    /// Whether a **question** owns the sheet rather than the player. A
    /// `ByHand` sheet becoming a `ForChoice` one moves no other field in the
    /// gate: the ticks and the filter are kept on purpose.
    const fn for_choice(self) -> bool {
        matches!(self, Self::ForChoice)
    }
}

#[derive(Default, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent revision-gate inputs
struct BrowserGate {
    comparison: baylee_client_core::browser::compare::Compare,
    sides: Option<[baylee_client_core::browser::BrowseZone; 2]>,
    /// Whose the sheet is, which carries whether it stands at all.
    sheet: SheetOwner,
    /// Which zone boxes are ticked, empty being "Alle".
    ///
    /// The whole set and not one zone, because ticking a second pile merges
    /// it into the list without changing anything else the gate can see: a
    /// comparison that kept only "which tab" would draw the merge once and
    /// then never redraw it.
    ticked: std::collections::BTreeSet<baylee_client_core::browser::BrowseZone>,
    /// What is typed in the filter — **and where the caret and the selection
    /// stand in it**, which is why this is the buffer rather than its string.
    ///
    /// It was a `String`, so a caret that moved changed nothing this gate
    /// could see, while `tray::filter_runs` draws the box out of
    /// [`TextBuffer::segments`] — head, selection, tail and the bar between
    /// them, every one of them read off the state the comparison had thrown
    /// away. Measured in the running client on 14.09.2026: `abcdef` typed,
    /// then five `ArrowLeft`s, three of them holding shift, and the box did
    /// not change by a single pixel — then a `Backspace` deleted the **b**,
    /// which is the model saying the caret had been standing at 2 the whole
    /// time. The same defect the sort buttons had, one field further in.
    ///
    /// [`TextBuffer::segments`]: baylee_client_core::textbuf::TextBuffer::segments
    filter: baylee_client_core::textbuf::TextBuffer,
    /// Whether the filter box is holding the keyboard, which draws its rim.
    typing: bool,
    /// Which key the rows are in, and
    sort: baylee_client_core::browser::SortKey,
    /// which way up.
    descending: bool,
    /// Which shape the rows are drawn in.
    ///
    /// Read out of `ClientSettings` rather than the `Browser`, which is the
    /// one field here that does not come off the model — and it is here for
    /// the reason the two above it are: the mode is a control on this panel,
    /// so a panel that could not see it changing is three buttons that do
    /// nothing.
    view: baylee_client_core::browser::ViewMode,
    /// The filter builder the gear opens, whole, while it stands.
    ///
    /// Its own field for the reason every one above is: the builder is drawn
    /// out of this model (`filterui::floating_popover`), and most of what its
    /// buttons do leaves the box's text where it was — "Bedingung
    /// hinzufügen…" opens a list, ✕ and "Fertig" shut the panel, and
    /// resetting an empty filter changes nothing but the panel. Without it
    /// the gate saw none of that, so every such press changed the model and
    /// redrew nothing until another player's move rebuilt the sheet (report
    /// 01a2385f, 02.12.2026).
    builder: Option<baylee_client_core::filterdialog::FilterPanel>,
    /// Another pile being looked at while a question is about its own.
    peek: Option<baylee_client_core::browser::BrowseZone>,
    /// Where the keys stand in it.
    spot: Option<baylee_client_core::browser::spot::Spot>,
    /// What the question does not take is unfolded.
    others: bool,
    /// Whether every quick filter is shown.
    chips: bool,
    /// The statistics: how many own turns they look ahead, and for which
    /// card.
    figures: Option<(u8, Option<ObjectId>)>,
    /// The assistant, and the card its questions are about.
    helper: (baylee_client_core::browser::helper::Seen, Option<ObjectId>),
}

/// Which snapshot the overlay currently shows.
#[derive(Resource, Default)]
pub struct HudRevision {
    mana_preview: Option<crate::mana_ai::Preview>,
    lang: Option<Lang>,
    stack_selected: Option<ObjectId>,
    /// What is remembered: the account's part, and this game's.
    remembered: (
        baylee_client_core::recall::Kept,
        baylee_client_core::recall::Session,
    ),
    stack_window: usize,
    hand_order: crate::hand_order::HandOrder,
    seq: Option<u64>,
    prompt: Option<String>,
    /// Cursor position and choice selection — they change without a new
    /// snapshot (hover is per-frame, selection never leaves the client).
    hovered: Option<ObjectId>,
    /// The card whose picture a controller has up, and whether one is in hand.
    looks: (bool, Option<crate::pad::glance::Looks>),
    /// What the hovered card is, where only an administrator is shown it.
    secret: Option<overlay::Secret>,
    /// A touch hold can take over the same card from a keyboard or mouse.
    /// Only the input mode changes layout. Sliding to turn is a transform.
    reading_by_touch: bool,
    /// A card a log line names, under the pointer (#300).
    hovered_log: Option<LogHover>,
    selected: Vec<ObjectId>,
    /// Standing orders, autopilot, and inspected seat.
    orders: Option<baylee_client_core::automation::PhaseOrders>,
    autopilot: Option<AutoPilot>,
    focus: Option<PlayerId>,
    /// Preview size (resized via handle or shortcut).
    preview_scale: f32,
    /// The text step the interface's faces are set at (WP6): a step moves
    /// their clamps, so a new one is a new face.
    face_step: baylee_client_core::textface::Step,
    /// Whether cards are drawing their constructed face. Held on a key, so
    /// it changes between snapshots and has to be part of the redraw gate.
    faces: bool,
    /// Which filing of the card-text table this was drawn at. Text arrives
    /// over the network mid-game, and a face built before it lands says a
    /// good deal less.
    texts: u64,
    /// The last refusal, so that one appearing rebuilds the bar.
    ///
    /// Separate from `prompt` because it no longer replaces it: a refusal
    /// happens while a question is standing, and the two lines are drawn
    /// together.
    error: Option<baylee_client_core::i18n::Refusal>,
    /// What the connection is doing, so losing or regaining it redraws.
    ///
    /// The one thing in this struct that changes without the game changing at
    /// all: a socket goes away between snapshots, and the bar has to say so
    /// without waiting for a view that is not coming.
    link_note: Option<baylee_client_core::reconnect::LinkNote>,
    /// How much art has arrived, failed or been evicted.
    ///
    /// Same reason as `texts`, one asset later: a hand card is built with
    /// either its art or its constructed face, and which of those it should
    /// be changes when a load finishes. The table re-decides every frame and
    /// needs nothing here; a retained tree does.
    arrivals: u64,
    /// Where the combat focus points and how many declarations stand.
    ///
    /// Both change without a new snapshot — aiming and declaring never leave
    /// the client until the answer is sent — so without them here the combat
    /// line would be drawn once and then stay wrong for the whole step.
    combat: Option<(usize, usize, usize)>,
    /// The value a number choice stands at. It changes with no new snapshot —
    /// stepping X never leaves the client until Confirm — so without it the
    /// stepper would draw the opening value and then stay wrong.
    number: Option<u32>,
    /// Which entry of the *answer* chooser is picked — a colour, a seat, a
    /// cast option, a creature type.
    ///
    /// The same reason as `number`, and it was missing for the same reason it
    /// is easy to miss: picking one never leaves the client until Confirm, so
    /// nothing else in this struct moved and the brass highlight stayed on
    /// whichever entry happened to be picked when the tree was last built.
    /// It is also what makes a `Feel` safe on those buttons — `feel` owns
    /// their `BackgroundColor` from the first frame, so a fill that depends
    /// on state is only honest while the state is in this gate.
    choice: Option<usize>,
    /// What is armed and waiting for its second tap. Unlike a priority hold,
    /// which always arrives with a new `seq`, this never leaves the client at
    /// all — so without it here the armed row would never be drawn.
    armed: Option<crate::Armed>,
    /// The cast chooser this client opens before it floats anything: which
    /// card, how many ways, and which row the cursor is on.
    ///
    /// `armed`'s neighbour and for its reason: the chooser is entirely the
    /// client's, so opening it, walking it and closing it all happen with no
    /// new snapshot and nothing else in this struct moving. The three fields
    /// are what a redraw depends on; the ways themselves are rebuilt from
    /// `LegalActions` whenever the list is read, so a change in them arrives
    /// with the `seq` that caused it.
    cast_menu: Option<(ObjectId, usize, usize)>,
    /// The window's logical size, rounded to whole pixels.
    ///
    /// Nothing in this struct followed the *window* before, so a HUD built
    /// for one size stood there unchanged after a resize — latent everywhere
    /// the overlay reads `windows` (the hand zone does, at
    /// `overlay.rs`'s `spawn_hand_zone`), and no longer latent at all once the
    /// zone browser is placed from a band whose height is the window's. A
    /// rebuild on resize is cheaper than a system clamping the sheet every
    /// frame, and it fixes the hand zone on the way past.
    window: (i32, i32),
    /// The rectangle the hover preview must keep clear of (an open ability
    /// sheet / mana bubble or drawer), rounded to whole logical pixels and
    /// tracked only while a hover preview is open.
    keep_out: Option<[i32; 4]>,
    /// Which chair the table is shown from, by its change count
    /// (`Duel::perspective_epoch`): a press on a controlled player's chip
    /// changes the hand with no new snapshot.
    perspective: u32,
}

/// Palette, kept in one place so the overlay reads as one design.
pub use baylee_client_kit::palette;

/// The generated surfaces the overlay is drawn on.
#[derive(Resource, Clone)]
pub struct UiSheets {
    /// A sheet of parchment, stretched over whatever it is drawn on.
    pub parchment: Handle<Image>,
}

/// Generates the overlay's own surfaces at startup.
///
/// Arithmetic rather than a picture, for the reason `docs/legal.md` §2 gives
/// about the felt: ornament is the easiest thing to borrow by accident.
pub fn setup_sheets(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(UiSheets {
        parchment: images.add(crate::table::image_of(
            &baylee_client_core::tabletop::parchment(512),
        )),
    });
}

/// A sheet of parchment as a node's own surface.
///
/// Stretched, so a slip and a dialog are each *one* sheet rather than a wall
/// of tiles — see [`tabletop::parchment`](baylee_client_core::tabletop::parchment).
pub fn sheet(sheets: &UiSheets) -> ImageNode {
    ImageNode {
        // `Auto` is the default and it sizes the *node* to the image, which
        // on a 512-pixel sheet drops a bright square into the middle of every
        // panel it is put on. Stretch is what makes it a surface rather than
        // a picture.
        image_mode: NodeImageMode::Stretch,
        ..ImageNode::new(sheets.parchment.clone())
    }
}

/// The corner a sheet is cut with, as a number.
///
/// Spelled out as well as wrapped for [`BTN_R`]'s reason and one more: a child
/// drawn inside a sheet has to be cut *concentrically* with it, which is this
/// number less the border it sits inside, and a child that guessed would show
/// as a square corner in a round one.
pub const SHEET_R: f32 = 14.0;

/// The corner a sheet is cut with. Rounder than a button, because it is a
/// larger object and a sheet with a button's radius reads as a big button.
pub fn sheet_radius() -> BorderRadius {
    BorderRadius::all(px(SHEET_R))
}

/// The parchment as a *child* of the node it covers, rather than as that
/// node's own image.
///
/// This is a bug fix with a shape worth keeping. [`sheet`] inserted on the
/// panel itself paints the **content box** — so a sheet with `padding` on it
/// drew the parchment in the middle and flat [`palette::PARCHMENT`] in a ring
/// around it, sixteen pixels wide on the browser and twenty-two on the prompt
/// slip, with the sheet's own rounded corners cut *inside* the panel's. That
/// is the "the background still looks strange" the owner reported: two
/// concentric rounded rectangles in two different colours where there should
/// have been one sheet.
///
/// An absolutely-positioned child is measured against its parent's padding
/// box, which is exactly the area that was missing, and it is out of flow so
/// it costs the column no gap and the layout no row. The radius is the
/// parent's less the one-pixel border it sits inside, so the two curves are
/// concentric rather than nested.
///
/// [`Pickable::IGNORE`] because it is a surface, not a control: without it
/// the sheet is the topmost hit under every pointer on the panel.
pub fn sheet_surface(sheets: &UiSheets) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            border_radius: BorderRadius::all(px(SHEET_R - 1.0)),
            ..default()
        },
        sheet(sheets),
        Pickable::IGNORE,
    )
}

/// The soft radius + shadow every button and panel shares.
pub fn soft_shadow() -> BoxShadow {
    BoxShadow::new(
        palette::SHADOW,
        Val::Px(0.0),
        Val::Px(2.0),
        Val::Px(0.0),
        Val::Px(6.0),
    )
}

/// An upward shadow for a panel standing over the table.
fn upward_shadow() -> BoxShadow {
    BoxShadow::new(
        palette::SHADOW,
        Val::Px(0.0),
        Val::Px(-4.0),
        Val::Px(0.0),
        Val::Px(14.0),
    )
}

/// The soft corner radius for buttons and tabs, as a number.
///
/// Spelled out as well as wrapped, because one thing on this screen wants it
/// on two corners and not on the other two: the drawer grows out of the shelf,
/// so it is rounded at the top and square where it meets the lip.
pub const BTN_R: f32 = 6.0;

/// The soft corner radius for buttons and tabs.
pub fn btn_radius() -> BorderRadius {
    BorderRadius::all(px(BTN_R))
}

/// Roughly how wide `text` is at `size`, before anything has been laid out.
///
/// `bevy_ui` measures text *during* layout, which is one frame too late for a
/// decision the layout itself depends on: the ledge has to know how wide its
/// question is in order to decide whether the question fits beside its
/// neighbours. So this is the estimator `hud::stack` already cuts card names
/// with — `stack::CHAR_WIDTH` of the nominal point size per character — with
/// the one correction a bold face needs, which Inter's own advance widths put
/// at about 3.5%. Full-width glyphs take a whole em and combining marks
/// add no advance.
///
/// It is an estimate and is allowed to be. What it feeds is a choice between
/// three arrangements with tens of pixels between them
/// ([`baylee_client_core::ledge::arrange`]), not a position: the rungs are
/// far enough apart that a few percent either way picks the same one. Nothing
/// is ever *placed* from this.
#[must_use]
pub fn text_width(text: &str, size: f32, bold: bool) -> f32 {
    use unicode_width::UnicodeWidthChar;
    let ems: f32 = text
        .chars()
        .map(|c| match c.width() {
            None | Some(0) => 0.0,
            Some(1) => stack::CHAR_WIDTH,
            Some(_) => 1.0,
        })
        .sum();
    ems * size * if bold { 1.035 } else { 1.0 }
}

/// `text` as far as it is about `width` wide ([`text_width`]), with an
/// ellipsis where something was cut.
#[must_use]
pub fn text_within(text: &str, size: f32, bold: bool, width: f32) -> String {
    if text_width(text, size, bold) <= width {
        return text.to_owned();
    }
    let mut kept: String = text.to_owned();
    while kept.pop().is_some() {
        let cut = format!("{}\u{2026}", kept.trim_end());
        if text_width(&cut, size, bold) <= width {
            return cut;
        }
    }
    String::new()
}

#[test]
fn a_text_too_long_for_its_room_ends_in_an_ellipsis() {
    assert_eq!(text_within("Sanctuary", 10.0, true, 200.0), "Sanctuary");
    for (long, cut) in [
        ("A gateway with a very long name", "A gateway"),
        (
            "\u{738b}\u{56fd}\u{306e}\u{57ce}\u{304b}\u{3089}\u{6765}\u{305f}\u{8005}",
            "\u{738b}\u{56fd}",
        ),
    ] {
        let said = text_within(long, 10.0, true, 80.0);
        assert!(
            said.starts_with(cut) && said.ends_with('\u{2026}'),
            "{said}"
        );
        assert!(text_width(&said, 10.0, true) <= 80.0, "{said}");
    }
    assert_eq!(text_within("Sanctuary", 10.0, true, 1.0), "");
}

/// A keycap's side, as a multiple of the legend on it.
///
/// A square and not a disc, because what it stands for is a **key**: the
/// character on it is the one a player presses, and a keyboard has no round
/// keys. It was a roundel and read as a bullet — an ornament numbering a list
/// rather than a control naming a keystroke.
///
/// A *ratio* and not a side, because caps are drawn at more than one size. It
/// was 21 px flat, which is 1.9 times the ability sheet's 11-pt rows and was
/// right there and wrong everywhere else: that sheet's smaller footer legend
/// sat in the same 21-px box, so the quietest key on it had the largest cap.
pub const KEYCAP_SIDE: f32 = 1.9;

/// The picture of a controller's button to the letters beside it, as in the
/// shell's prompts.
pub const PAD_SIGN: f32 = 1.8;

/// The keycap's corner radius, and the ability sheet's row radius.
///
/// One constant for both, so a cap reads as a key sitting *in* its row rather
/// than as a second, differently-cornered object on it. A key is a square
/// with its corners taken off, which is what a small radius on a 21-pixel
/// square is; half the side is the circle it used to be.
pub const KEYCAP_R: f32 = 4.0;

/// Whether a legend is the picture of a controller's button.
#[must_use]
pub fn is_pad_sign(legend: &str) -> bool {
    !legend.is_empty() && legend.chars().all(baylee_client_kit::glyph::pad::is_one)
}

/// One key, drawn as the key it is.
///
/// A key gets named in more than one register: on a row of the ability sheet,
/// where the digit is what arms it; in that sheet's footer, where `Esc` is
/// the way out; and on the ledge, where an answer carries the chord that
/// sends it. A player should not have to learn twice that a small square
/// means "press this". `lobby::ui::chip` is the same idea in the panel
/// register, which is where the settings screen draws every binding.
///
/// It **grows with its legend**: a digit is one character and `⇧Tab` is four,
/// so the side is a floor and not a width. Anything else would either clip
/// the word or make every digit sit in a box wide enough for the longest key
/// on the keyboard. The box grows with the *size* too — see [`KEYCAP_SIDE`].
///
/// Three colours and none of them derived from another, because they say
/// three different things. `ink` is the legend's: on a row the cap is a
/// control and is written in full ink, in a footer it is a reminder of a key
/// that is always there and is written in the same grey as the words beside
/// it. `border` is the cap's own edge, and it is the one this function used
/// to decide for itself — *parchment* knowledge (ink at the edge of brass,
/// soft grey otherwise) baked into a shape that is not parchment's. The ledge
/// draws caps on a dialog, where that rule gives the wrong answer, so the
/// edge is the caller's to name and `sheet::cap` is where the old one lives
/// on.
pub fn keycap(
    commands: &mut Commands,
    fonts: &UiFonts,
    legend: &str,
    fill: Color,
    ink: Color,
    border: Color,
    size: f32,
) -> Entity {
    // A controller's button is a picture with an edge of its own.
    if is_pad_sign(legend) {
        return commands
            .spawn((
                Text::new(legend.to_string()),
                TextFont {
                    font: bevy::text::FontSource::Handle(fonts.signs.clone()),
                    font_size: FontSize::Px(size * PAD_SIGN),
                    ..default()
                },
                TextColor(ink),
                TextLayout::no_wrap(),
                crate::pad::overlay::Sign(ink),
                Pickable::IGNORE,
            ))
            .id();
    }
    let side = size * KEYCAP_SIDE;
    let key = commands
        .spawn((
            Node {
                min_width: px(side),
                height: px(side),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(px(size * 0.45)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(KEYCAP_R)),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(border),
            Pickable::IGNORE,
        ))
        .id();
    let glyph = commands
        .spawn((
            Text::new(legend.to_string()),
            tf_bold(fonts, size),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(key).add_child(glyph);
    key
}

// ------------------------------------------------ what lies over what, and why
//
// Six numbers rather than six literals scattered over four files, because a
// `ZIndex` only ever orders a node **among its own parent's children**: every
// one of these is a direct child of [`HudRoot`], they are therefore all
// comparable, and the only way to see whether they are right is to read them
// together. Two siblings sharing a number are settled by the order they were
// spawned in, which is how the seat bars — a *second* retained tree, whose own
// root was tied with this one at zero — came to be drawn straight through the
// zone browser's dialog.
//
// These order **nothing outside `HudRoot`**. bevy sorts root nodes by
// `(GlobalZIndex, ZIndex)` and only then walks each subtree, so every other
// root in this client is either wholly above or wholly below all six: the seat
// bars at `GlobalZIndex(-1)` are under them, and [`crate::depart`]'s flying
// card, [`sheet`]'s ability sheet and [`crate::lifeflash`]'s number are over
// them, in that order.
//
// The order says one thing: **a surface that is answering a question stands
// over a surface that is merely showing one.** The veil is the hinge — what is
// below it goes dark, what is above it stays lit.

/// The stack of spells waiting to resolve.
pub const Z_STACK: i32 = 1;
/// The hand zone: the cards and the ground they lie on.
pub const Z_HAND: i32 = 2;
/// The veil over the table, behind a dialog holding the whole answer.
pub const Z_VEIL: i32 = 3;
/// The ledge: the edge the hand zone ends at, carrying the question, its
/// answers, the mana pool and the two ways out — and so the one surface a
/// veil must never dim.
///
/// It was `Z_SLIP`, for the prompt slip that used to float here and said the
/// same thing about itself. The name changed; the reason did not.
pub const Z_LEDGE: i32 = 4;
/// The zone browser's dialog — and the end screen's sheet, which is over a
/// veil of its own under a different root and wants the same answer.
pub const Z_SHEET: i32 = 5;
/// The tray, which stands over the sheet it puts away.
///
/// The one rung that is a *requirement* rather than a reading of the scene.
/// The band a sheet is placed in stops [`EDGE`] above the hand zone, which
/// is twelve pixels and was exactly enough while the shelf was the only
/// thing on that edge; the tray is taller than that gap by seventeen, so a
/// **maximised** sheet covers more than half of its button. The owner asked
/// for the opposite in the same breath as the strip itself — *"Demnach ist
/// der Button im Tray immer sichtbar"* — so the strip is lifted over the
/// sheet rather than the band being shortened for every sheet by the height
/// of a strip that stands at one end of it.
///
/// It is still under [`Z_PREVIEW`], because a preview describes what is
/// under the pointer and the button is something a pointer can be over.
pub const Z_TRAY: i32 = 6;
/// The game menu, which stands over the strip its own button is on.
///
/// The one thing on this screen allowed to cover the zones button, and it is
/// allowed because of what the sentence beside [`Z_TRAY`] actually asked for.
/// That was about a **maximised sheet** — something that stands for as long
/// as it is left there. The owner's own gloss on 19.09.2026: *"Es bedeutet
/// nicht, dass dieser immer im Viewport sein muss, sondern dass er immer
/// irgend wie erreichbar sein soll … Er ist ein ganz gewöhnlicher Button wo
/// ein ausklapbares Menü (Submenü vom Burger) durchaus drüber darf."* A menu
/// a player is holding open is not a panel that has buried a control; it is
/// in front of it until they press `Esc`.
///
/// Worth the rung rather than a comment, because the quote beside `Z_TRAY`
/// had already been read once as "must always be in the viewport" and cost a
/// design decision before anybody asked what it had been about.
pub const Z_MENU: i32 = 7;
/// And the rung is the *claim*, so it is checked where it is made rather
/// than in a test: a comparison of two constants is constant, and a test
/// asserting one is a test that cannot fail for the reason it was written.
const _: () = assert!(
    Z_MENU > Z_TRAY,
    "the menu stands in front of the zones button until the player closes it"
);
/// The game log's panel (#262): the shelf's rung.
///
/// It stands on the strip and covers nothing of the shelf's, so among the
/// things it could meet it is the one that is only *showing*. A zone dialog
/// that is answering a question stands over it, and so does the menu, which
/// the player opened last.
pub const Z_LOG: i32 = Z_LEDGE;
const _: () = assert!(
    Z_LOG < Z_SHEET,
    "the log only shows the game; a dialog answering a question stands over it"
);
/// The hover preview, which describes whatever is under the pointer and so has
/// to stand over all of it — including a row of the dialog.
pub const Z_PREVIEW: i32 = 10;
/// The bar a question leaves while it is put aside: over everything of the
/// table's, a preview too, because it is the one thing the game waits for.
/// What stands over it hangs from roots of its own (the settings, the report
/// sheet), and the game menu, which opens away from it.
pub const Z_WAITING: i32 = Z_PREVIEW + 1;

/// How far anything fixed to the edge of the window stands off it.
///
/// One number, because the seat-tab strip, the phase rail under it, the mana
/// chip and the zone browser's own margin were a single column of things down
/// the left of the screen standing at 8, 10, 12 and 12. Nothing about the
/// difference meant anything — it was three people picking a number — and an
/// eye reading down that edge sees the disagreement long before it can name
/// it. Two of those four are gone now (the seat bars are on the table), and
/// the number outlived them: it is what the stack, the tray and the browser
/// all stand off by — and since §10.2 step 5 put the two ways out of a game
/// on the shelf, it is what *everything* pinned to an edge stands off by.
/// There is no exception left.
///
/// The hand zone keeps its own ten: its edge is never seen (it is full-width
/// and its cards are centred), and the number is load-bearing arithmetic in
/// [`hand`]'s spread rather than an inset.
pub const EDGE: f32 = 12.0;

/// The report button's side: a square the height of every button on the
/// shelf, standing [`EDGE`] into the window's top-right corner (#309,
/// `crate::report`).
pub const CORNER_BUTTON: f32 = ledge::BUTTON_H;

/// The line every panel pinned to the window's top keeps below: the report
/// button's foot and a gap. The stack, the zone dialog's band, the log, the
/// ability sheet and the hover preview all stood at [`EDGE`] and so reached
/// the corner the button stands in; the button is over everything
/// (`GlobalZIndex`), so a panel under it would lose its corner to it — and a
/// preview's corner is where its card's name and mana cost are printed.
///
/// No seat's place on the table reaches the corner at any seat count or
/// window the client supports (`camera_tests::
/// the_report_corner_lies_on_no_seat_s_place`), so the table itself gives
/// nothing up.
pub const TOP_CLEAR: f32 = EDGE + CORNER_BUTTON + 8.0;

/// What the sheets keep free over and under them: the corner buttons and the
/// hand. On a phone, where nothing stands in the corner a sheet would hide
/// for good and the hand peeks, a sheet has the whole height over the bar.
#[must_use]
pub fn sheet_edges(window: Vec2) -> (f32, f32) {
    use baylee_client_core::tableview::TableFrame;
    if TableFrame::of(window.x, window.y) == TableFrame::Phone {
        (EDGE, PHONE_FLOOR)
    } else {
        (TOP_CLEAR, HAND_ZONE_H)
    }
}

/// Where the report button stands in a window `window` logical pixels big,
/// for the tests that hold every panel clear of it, and for the ring's home
/// shot, which keeps below it (`camera::reaches_the_top`).
#[must_use]
pub fn report_corner(window: Vec2) -> Rect {
    Rect::new(
        window.x - EDGE - CORNER_BUTTON,
        EDGE,
        window.x - EDGE,
        EDGE + CORNER_BUTTON,
    )
}

/// How far from the window's right edge the square beside the report
/// button stands: where a debug build's language-model panel folds to
/// (`crate::tablellm`). Above [`TOP_CLEAR`], so no panel pinned to the top
/// reaches it, and on no seat's place (`camera_tests::
/// the_corner_beside_the_report_button_lies_on_no_seat_s_place`).
pub const BESIDE_CORNER: f32 = EDGE + CORNER_BUTTON + 6.0;

/// The square beside the report button in a window `window` big.
#[must_use]
pub fn beside_corner(window: Vec2) -> Rect {
    Rect::new(
        window.x - BESIDE_CORNER - CORNER_BUTTON,
        EDGE,
        window.x - BESIDE_CORNER,
        EDGE + CORNER_BUTTON,
    )
}

/// What the HUD stands in over the table's two top corners, in a window
/// `window` big: the arrangement pill at the left (at its widest name) and
/// the report button with the square beside it at the right, each down to
/// [`TOP_CLEAR`]. Ink pinned to the table that would reach either is drawn
/// somewhere else (`seatbar::attached::plate_on`).
#[must_use]
pub fn hud_corners(window: Vec2) -> [Rect; 2] {
    let pill = crate::arrangement::widest_pill();
    [
        Rect::new(0.0, 0.0, EDGE + pill + 4.0, TOP_CLEAR),
        Rect::new(
            window.x - BESIDE_CORNER - CORNER_BUTTON - 4.0,
            0.0,
            window.x,
            TOP_CLEAR,
        ),
    ]
}

/// The replay bar's root rung: below the ordinary HUD and the end screen.
/// Its controls must not cover a preview or answer through the end veil.
pub const G_REPLAY_BAR: i32 = -2;
/// Replay sheets and the seat picker: above the bar, still below the HUD.
pub const G_REPLAY_SHEET: i32 = -1;
/// The end screen's root rung: over every other root of the table
/// (`GlobalZIndex(0)`, the seat bars at -1). See [`finish`].
pub const G_FINISH: i32 = 1;
/// The hover preview's root rung while the end screen stands.
///
/// The end screen writes the game's whole log, and a card its lines name is
/// a link that opens the table's preview, as the log panel's does. The
/// preview is a child of [`HudRoot`] and was ordered with it, at
/// `GlobalZIndex(0)`: under the end screen it was opened from, where a
/// player hovering the link saw it only through the veil, behind the sheet.
/// A preview describes whatever is under the pointer and stands over all of
/// it ([`Z_PREVIEW`]); once the end screen is up, that includes the sheet.
pub const G_PREVIEW_OVER_FINISH: i32 = 2;
const _: () = assert!(
    G_PREVIEW_OVER_FINISH > G_FINISH,
    "a preview opened from the end screen stands over it"
);

/// A card's corner radius for a given rendered width.
///
/// The number is the printed one — 3 mm on a 63 mm card, 4.76% — and it has
/// to be, because the card material cuts its own corners at exactly that
/// radius (`PRINTED_CORNER` in `shaders/card_ui.wesl`). This node clips its
/// child and carries the drop shadow, so a rounder radius here would slice
/// into the printed border and leave the shadow hanging off the corners. It
/// used to be 10%, from before the shader cut anything at all.
fn card_radius(width: f32) -> BorderRadius {
    BorderRadius::all(px(width * 0.0476))
}

/// The preview's corner radius — a touch rounder than a physical card
/// (~8%), subtler than the cards on the table.
fn preview_radius(width: f32) -> BorderRadius {
    BorderRadius::all(px(width * 0.08))
}

/// One color per team, so allied seats read as one side at a glance.
/// `None` is the neutral default.
#[must_use]
pub fn team_color(team: Option<u8>) -> Color {
    match team {
        None => palette::MUTED,
        Some(0) => Color::srgb(0.45, 0.62, 0.90),
        Some(1) => Color::srgb(0.70, 0.50, 0.88),
        Some(2) => Color::srgb(0.42, 0.80, 0.55),
        Some(3) => Color::srgb(0.88, 0.55, 0.55),
        _ => Color::srgb(0.80, 0.80, 0.60),
    }
}

/// The colour a seat is named by, as `reader` sees it: [`palette::ACTIVE`]
/// for the reader's own seat and its team's [`team_color`] for any other.
///
/// The seat bar's swatch and the game log's both draw it, so a line in the
/// log and the bar of the player it is about wear one colour.
#[must_use]
pub fn seat_colour(reader: PlayerId, statics: Option<&GameStatic>, player: PlayerId) -> Color {
    if player == reader {
        return palette::ACTIVE;
    }
    team_color(statics.and_then(|s| s.seats.iter().find(|i| i.player == player)?.team))
}

/// The abilities the chooser should draw for `object`.
pub fn ability_options(
    duel: &Duel,
    lang: Lang,
    object: ObjectId,
) -> Option<Vec<crate::abilities::AbilityOption>> {
    let view = duel.view.as_ref()?;
    let interaction = duel.interaction.as_ref()?;
    let options = crate::abilities::only_colours(
        crate::abilities::options_for(
            lang,
            view,
            interaction,
            object,
            (duel.ability_menu == Some(object))
                .then(|| duel.asking_tap())
                .flatten(),
        ),
        duel.bubble_colours(object),
    );
    (!options.is_empty()).then_some(options)
}

/// The two resources that say how a card is moving right now.
///
/// One `SystemParam` and not two parameters, and the reason is a ceiling
/// rather than taste: bevy implements `IntoSystemSet` for system functions of
/// up to sixteen parameters, and [`sync_overlay`] already had sixteen. A
/// seventeenth does not fail where it is written — it fails at every
/// `.before()` and `.after()` that names the system, with an error about the
/// *ordering*, which is a long way from the line that caused it.
#[derive(bevy::ecs::system::SystemParam)]
pub struct CardMotion<'w> {
    /// When each card last caught the light.
    pub sheen: Res<'w, crate::sheen::Sheen>,
    /// Which card is under the finger, and where that has put it.
    pub touch: Res<'w, crate::touch::Touched>,
    /// The hover preview's opening ([`overlay::PreviewPop`]). Optional for
    /// the reason the render resources are: a headless harness that does not
    /// animate has none, and its preview simply stands and goes.
    pub preview: Option<ResMut<'w, overlay::PreviewPop>>,
}

/// A sheet that only shows something and is drawn on a gate of its own.
type SheetToRead = Or<(
    With<revealed::RevealSheet>,
    With<dungeonmap::sheet::DungeonSheet>,
    With<planeplate::Plate>,
    With<administrator::HandsDock>,
)>;

/// The overlay's retained tree, as the two things a rebuild has to tell
/// apart.
///
/// One `SystemParam` for the reason [`CardMotion`] gives — [`sync_overlay`]
/// stands at bevy's sixteen-parameter ceiling and a seventeenth fails at
/// every `.before()` that names it rather than where it is written.
///
/// Retained replay bar and sheet nodes when mounted inside [`HudRoot`].
pub type ReplayParts = Or<(
    With<ledge::replay_bar::ReplayBar>,
    With<ledge::replay_bar::ReplaySheet>,
)>;

/// The set exists because a rebuild is no longer a clean sweep.
/// [`HudRevision`] counts the hover, so the tree is torn down whenever the
/// pointer moves; [`ledge::LedgeShelf`] is the one node that must not be, and
/// its doc comment has the whole reason. So the root is kept, its children
/// are despawned, and the shelf is passed over.
#[derive(bevy::ecs::system::SystemParam)]
pub struct OverlayTree<'w, 's> {
    /// The stack panel's scroll position, size and body, which the sweep keeps in step.
    pub stack_scroll: Query<
        'w,
        's,
        (
            &'static ScrollPosition,
            &'static ComputedNode,
            &'static stack::StackBody,
        ),
    >,

    /// The players' strip, which a phone's stack panel ends beside
    /// ([`stack::panel_room`]).
    pub players_strip: stack::StripQuery<'w, 's>,

    /// The root, and whatever hangs off it.
    pub root: Query<'w, 's, (Entity, Option<&'static Children>), With<HudRoot>>,
    /// The shelf, so a child can be recognised as the one to keep.
    pub shelf: Query<'w, 's, Entity, With<ledge::LedgeShelf>>,
    /// The drawer's node, which is kept for the same reason and is a second
    /// query rather than an `Or` with the shelf: two things survive the sweep
    /// and they survive it for two arguments, so a reader of this struct
    /// should have to see both.
    pub drawer: Query<'w, 's, Entity, With<ledge::drawer::DrawerRoot>>,
    /// The zone dialog's veil, kept for a third argument: the dialog is
    /// rebuilt on a gate of its own ([`tray::TrayRevision`]), because it draws
    /// from no hover at all and this system's gate counts one.
    pub veil: Query<'w, 's, Entity, With<TableVeil>>,
    /// And the dialog's panel. A fourth query rather than an `Or` with the
    /// veil, and here the pair is *forced* rather than merely clearer: a
    /// `ZIndex` orders a node among its own parent's children, and the veil
    /// ([`Z_VEIL`]) and the panel ([`Z_SHEET`]) have the shelf's [`Z_LEDGE`]
    /// between them. Wrapping the two in one node would put the shelf behind
    /// the veil — and the shelf is where the question the dialog is answering
    /// is written.
    pub panel: Query<'w, 's, Entity, With<TrayBand>>,
    /// The bar of a question put aside, on the dialog's own terms: it stands
    /// while the player looks round the table, which is one pointer move
    /// after another.
    pub bar: Query<'w, 's, Entity, With<tray::WaitingBar>>,
    /// The tray, kept for the drawer's argument exactly: it is spawned once
    /// beside the shelf and its whole job is to be there whether or not
    /// anything else is. A fifth query and not an `Or`, for this struct's
    /// standing reason — six things survive the sweep for six arguments, and
    /// a reader should have to see each one.
    pub tray: Query<'w, 's, Entity, With<ledge::tray::TrayStrip>>,
    /// The step of the turn on a phone's bar, its sheet, and what stands
    /// beside the hand.
    #[allow(clippy::type_complexity)]
    pub steps: Query<'w, 's, Entity, Or<(With<StepChip>, With<StepSheet>, With<HandTools>)>>,
    /// The players' strip (#264), on the tray's argument: its buttons hold
    /// the pointer's warmth and three movements each, and a sweep on every
    /// pointer move would start all of them again.
    pub players: Query<'w, 's, Entity, With<ledge::players::PlayersStrip>>,
    /// The game menu's panel, on an argument that is neither the tray's nor
    /// the players' strip's. Those two are always there; this one is there only while a
    /// player holds it open — and what it has to survive is the *rebuild the
    /// second press causes*. Arming the concession changes
    /// [`ledge::LedgeRevision`], which rebuilds the shelf's columns, so a
    /// panel that lived among them would be despawned in the half second
    /// between the two presses of the one decision in this client that has no
    /// undo.
    pub menu: Query<'w, 's, Entity, With<ledge::menu::MenuPanel>>,
    /// The game log's panel (#262), on the menu's argument: it is up while
    /// the player holds it open, and its lines are appended rather than
    /// rebuilt, which a sweep on every pointer move would undo.
    pub log: Query<'w, 's, Entity, With<ledge::log::LogPanel>>,
    /// The AI log's panel, kept on the same terms as [`Self::log`].
    pub ai_log: Query<'w, 's, Entity, With<ledge::ai_log::AiLogPanel>>,
    /// The replay transport bar and its sheets/picker when mounted on `HudRoot`,
    /// governed by [`ledge::replay_bar::ReplayBarRevision`] instead of hover rebuilds.
    pub replay: Query<'w, 's, Entity, ReplayParts>,
    /// The standing hover preview's nodes, which a rebuild does not sweep
    /// blindly: it replaces them with the new preview's, or hands them over
    /// to their leaving ([`overlay::leave`]) when the pointer has left.
    pub rising: Query<'w, 's, (Entity, &'static overlay::PreviewRise)>,
    /// A preview already leaving, kept through the sweep until it has sunk
    /// ([`overlay::pop_the_preview`] despawns it).
    pub leaving: Query<'w, 's, Entity, With<overlay::PreviewLeave>>,
    /// The preview's resize handle, which a leaving preview gives up.
    pub resize: Query<'w, 's, Entity, With<PreviewResize>>,
    /// The sheet holding up another seat's reveal ([`revealed`]), on the
    /// log's argument and with a louder symptom: it is drawn on a gate of its
    /// own (`revealed::RevealRevision`), and a sweep took it on every rebuild
    /// of this tree — which a pointer resting on one of its cards *causes*,
    /// since the preview it opens is part of this tree. The sheet stood up
    /// again, the card under the pointer was a new entity, the preview closed
    /// and opened, and so on while the pointer rested: the reveal flickered
    /// and the preview with it (owner, 12.10.2026).
    ///
    /// The map of a dungeon opened to look at stands on the same terms.
    pub reveal: Query<'w, 's, Entity, SheetToRead>,
    /// The retained hand zone, rebuilt only when hand cards, playability,
    /// selection, grouping, width, or perspective actually change — never on
    /// pointer hover moves or unrelated phase ticks.
    pub hand: Query<'w, 's, Entity, With<HandScroll>>,
    /// What the retained hand zone was last built from.
    pub hand_key: Local<'s, Option<hand::HandZoneKey>>,
    /// The drawer's **panel**, as a box rather than as an entity — and the one
    /// field here that is not about surviving the sweep.
    ///
    /// It is the preview's keep-out: a hand card's preview is placed centred
    /// on that card and just above the ledge, and the drawer grows upward out
    /// of the ledge centred on the same middle, so a colour chooser and the
    /// preview of the card asking for the colour arrive at the same height by
    /// construction. [`hand::preview_place`] takes it and moves the panel
    /// sideways.
    ///
    /// The **panel** and not [`ledge::drawer::DrawerRoot`], which is the full
    /// width of the window and empty most of the time — a keep-out cut from
    /// the root would push every preview off whichever edge it was nearest,
    /// on every frame, for a drawer that is not open. An empty drawer has no
    /// panel and this query is empty with it, which is what makes the closed
    /// case cost nothing rather than needing a flag to ask about.
    ///
    /// It lives in this struct for the ceiling the doc above names:
    /// [`sync_overlay`] stands at bevy's sixteen parameters and this is a
    /// seventeenth wherever else it is written. A `SystemParam` costs one.
    pub drawer_box: Query<
        'w,
        's,
        (&'static ComputedNode, &'static UiGlobalTransform),
        With<ledge::drawer::DrawerZoom>,
    >,
    /// The zone dialog's ground, which a card of its own is shown beside.
    pub zone_dialog:
        Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<TrayPanel>>,
    /// The ability sheet (or mana bubble) standing beside a permanent, so the
    /// hover preview keeps clear of its buttons too.
    pub ability_sheet: Query<'w, 's, (&'static sheet::AbilitySheet, &'static sheet::SheetZoom)>,
}

impl OverlayTree<'_, '_> {
    /// Where the zone dialog stands.
    pub fn dialog(&self) -> Option<Rect> {
        let (computed, at) = self.zone_dialog.iter().next()?;
        let scale = computed.inverse_scale_factor;
        (computed.size().x > 0.0)
            .then(|| Rect::from_center_size(at.translation * scale, computed.size() * scale))
    }

    /// The sheet or drawer that a hover preview must not cover: the ability
    /// sheet (or mana bubble) standing beside a card, else the drawer growing
    /// out of the shelf.
    pub fn keep_out(&self) -> Option<Rect> {
        self.ability_sheet
            .iter()
            .find(|(_, zoom)| !zoom.is_closing())
            .and_then(|(sheet, _)| sheet.placed_rect())
            .or_else(|| {
                self.drawer_box.iter().next().map(|(computed, at)| {
                    let size = computed.size() * computed.inverse_scale_factor;
                    let centre = at.translation * computed.inverse_scale_factor;
                    Rect::from_center_size(centre, size)
                })
            })
    }
}

/// The zone dialog's own nodes, and the root they hang from.
///
/// [`tray::sync_tray`]'s counterpart to [`OverlayTree`]. It asks for the root
/// rather than being handed one because the two systems are independent: the
/// overlay can take the root away between two frames of the dialog standing —
/// a game that ends, a board that has not arrived — and the dialog has to find
/// that out rather than be told.
#[derive(bevy::ecs::system::SystemParam)]
pub struct TrayTree<'w, 's> {
    /// The tray's scrolling list, whose position the dialog keeps.
    pub scroll: Query<'w, 's, (&'static tray::TrayScroll, &'static ScrollPosition)>,
    /// The rail of piles beside it, which keeps its place the same way.
    pub rail: Query<'w, 's, &'static ScrollPosition, With<tray::TrayRail>>,
    /// The overlay's root, which both nodes are children of.
    pub root: Query<'w, 's, Entity, With<HudRoot>>,
    /// The veil, at [`Z_VEIL`] — **this dialog's**, and not the end screen's.
    /// [`TrayVeil`] carries the whole of why that distinction has to be in
    /// the query rather than in a comment.
    pub veil: Query<'w, 's, Entity, With<TrayVeil>>,
    /// The panel, at [`Z_SHEET`].
    pub panel: Query<'w, 's, Entity, With<TrayBand>>,
}

mod card;
/// Independent HUD roots that must leave with the table.
#[derive(Component)]
pub struct DetachedHud;

pub mod chosen_type;
pub mod controlbanner;
pub mod dungeonmap;
mod finish;
pub(crate) use finish::FinishSheet;
mod hand;
pub mod hint;
mod ledge;
pub mod lostbanner;
pub mod tower;
pub mod type_notice;
pub use ledge::ai_log::update_ai_log;
pub mod hand_drawer;
pub use baylee_client_kit::motion;
mod overlay;
#[cfg(test)]
pub(crate) use overlay::tests::lay_the_bar;
pub mod peeks;
mod preview_keys;
pub use preview_keys::shift_keycap;
pub mod administrator;
pub(crate) mod planeplate;
pub mod rail;
pub mod recallnote;
pub mod revealed;
pub mod ringmark;
pub mod scale;
mod scroll;
pub mod seatbar;
mod sheet;
pub use sheet::granted::{
    focus_granted_sheet, granted_click, granted_keys, granted_offers, sync_granted_sheet,
};
mod slip;
pub mod spectators;
pub mod stack;
pub mod tray;
pub mod whose;

#[cfg(test)]
mod tests;

use card::{FaceCtx, spawn_card_art};
use hand::{
    PreviewAt, preview_anchor, preview_art_size, preview_face, preview_place, spawn_hand_zone,
    underneath_place,
};
use overlay::BUTTON_GAP;
use stack::spawn_stack_panel;

pub use finish::{
    FinishExits, FinishRatings, despawn_finish, settle_the_sheet, spawn_finish, sync_finish_log,
};
pub use hand::apply_hand_scroll;
pub use hand::{ControlHandFrame, ControlHandLabel, HandArrival, arrive_the_hand};
/// Gentle lift while inspecting a hand card.
pub const HOVER_RAISE: f32 = 12.0;
pub use controlbanner::{show_control_banner, spawn_control_banner};
pub use hand::{ARMED_RAISE, HAND_ZONE_H, LEDGE_H, OVERLAY_CARD_H, OVERLAY_CARD_W};
pub use hint::{Hint, show_hint};
/// The one line the actions row carries, which `frontal` paints because the
/// row is drawn by a `MaterialNode` and a border on one is a question.
pub use ledge::LIP as LEDGE_LIP;
pub(crate) use ledge::drawer::target_seat_name as seat_called;
pub use ledge::drawer::{ATTACK_LIST_FOLD, sheet_asked};
pub use ledge::drawer::{
    DrawerReading, DrawerRevision, DrawerRoot, SheetPill, SheetSource, SheetTitle, sync_drawer,
    zoom_the_drawer,
};
pub use ledge::handtools::{HandTools, HandToolsRevision, sync_hand_tools};
/// The log panel's parts, which the chat window draws its Log tab with
/// (`crate::social::window`).
pub use ledge::log as logpanel;
pub use ledge::log::search as log_search;
pub use ledge::log::{
    CardLens, LogFoldToggle, LogFolds, LogHover, LogLink, LogPanel, LogRevision, follow_the_log,
    grow_the_log, hover_log_links, keep_the_folds, sync_log,
};
pub use ledge::menu::{
    MenuPanel, MenuRevision, MusicSlot, UpdateSlot, grow_the_menu, menu_key, menu_sizes,
    remembered::hang_pictures, roomy_rows, show_priority_switch, sync_menu,
};
pub use ledge::players::PlayersStrip;
pub use ledge::players::STRIPS_H;
pub use ledge::players::{
    ChipCrown, ChipInitiative, ChipTag, ControlBadge, GuestBadge, HintSeat, PlayersRevision,
    TagKind, control_badge, glow_the_players, show_the_control_badges, show_the_tags, sync_players,
};
pub use ledge::replay_bar;
pub use ledge::skip::{SkipControl, SkipHold, hold_to_skip, next_phase};
pub use ledge::stands_as_a_phone;
pub use ledge::steps::{
    StepChip, StepRevision, StepSheet, close_the_steps_on_a_press_outside, sync_steps,
};
pub use ledge::switches::{Resting, ShelfSwitch, press_switches, sync_switches};
pub use ledge::tray::{StripRevision, TrayZones, doors_clear_the_bar, sync_tray_strip};
pub use ledge::whole::take_the_whole_pile;
pub use ledge::{
    DecisionClockLabel, LedgeLayout, LedgeRevision, LedgeShelf, count_down_the_decision, sync_ledge,
};
pub(crate) use ledge::{PHONE_DOORS, PHONE_FLOOR};
pub use ledge::{Weight as ButtonWeight, answer_sized};
pub use lostbanner::{place_lost_banner, spawn_lost_banner, tick_lost_banner};
pub(crate) use overlay::PreviewBounds;
pub use overlay::answer_button;
#[cfg(test)]
pub(crate) use overlay::lit_by_the_question;
pub use overlay::{PreviewPop, despawn_overlay, pop_the_preview, sync_overlay};
pub use rail::same_team;
pub use rail::{
    DesignationFlash, flash_the_designation, glow_the_steps, pace_the_steps, pace_the_wait,
};
pub use scroll::scrolled;
pub use scroll::{
    HandScroll, PreviewScroll, Scrolls, follow_the_hover, keep_the_preview_scrolled, scrolls,
};
pub use seatbar::attached::clip_only_level;
pub use seatbar::attached::{PlateBeside, PlateMark, PlateMarkKind, PlateTab, plate_beside};
pub use seatbar::plateclock::{PlateClock, PlateClockRoot, sync_plate_clocks, tick_plate_clocks};
pub use seatbar::{
    BarRevision, LifeCell, SeatBar, SeatBarRoot, SeatInk, SeatStep, SeatTile, Shelf, Shelves,
    measure_shelves, place_seat_bars, stretch_step_tiles, sync_seat_bars,
};
pub(crate) use sheet::casts_beside_card;
pub use sheet::{
    AbilitySheet, AbilitySheetRoot, SheetClose, SheetNub, SheetPager, SheetRevision, SheetZoom,
    place_ability_sheet, sync_ability_sheet, zoom_the_sheet,
};
pub use slip::{SlipWash, wash_the_slip_in};
pub use stack::StackPanel;
pub use stack::{
    StackButton, StackDrag, StackFold, StackGrip, StackMotion, StackTextBar, StackTextBox,
    StackTextRow, StackTextScroll, TextNudge, ease_the_stack_in, fold_the_stack, stack_drag,
    stack_text, stack_text_keys,
};
pub use tray::band_of;
pub use tray::dim_the_table;
pub use tray::{TrayCarry, TrayReveal, TrayRevision, carry_the_rows, reveal_tray, sync_tray};
pub use tray::{WaitingBar, breathe_the_bar, sync_the_bar};

pub use seatbar::attached::describe_phase;
pub use seatbar::attached::highlight_player;

pub use baylee_client_kit::children::{
    add_child_if_alive, add_children_if_alive, despawn_children_if_alive, replace_children_if_alive,
};

#[cfg(test)]
mod damage_confirmation_tests;
