//! The zone browser: everything a choice can point at that is not on the
//! table.
//!
//! The battlefield is drawn as cards and the hand is drawn as cards, so a
//! choice among *those* needs no help — the player clicks the thing. Every
//! other zone a pending choice can reach is a number on a mat: a graveyard,
//! an exile pile, a command zone, the stack, and above all `looking_at` —
//! the cards the engine is *showing* this seat, which live in no zone it can
//! see at all. A library search offers seven object ids that appear nowhere
//! on screen; before this module the client's only honest answer was to
//! confirm whatever the interaction had defaulted to.
//!
//! # Cards already on the table
//!
//! Ordinary browsing complements the battlefield and hand, which are already
//! clickable. A mixed `ChooseCards` question is the exception: its automatic
//! sheet can cover the offered permanents while also asking about the stack
//! or another pile. That sheet repeats only the offered battlefield cards,
//! so every legal answer stays reachable inside the question's own dialog.
//! Board-only choices still use the table, and the hand remains outside it,
//! except a card question about permanents lying under their hosts (#305)
//! that a click on the table cannot answer (`offers_what_lies_under`).
//!
//! # The state it keeps, and the state it does not
//!
//! [`Interaction`] remains the single truth about the answer being
//! assembled. A [`Browser`] holds only what the *player* has said about the
//! panel — whether it is open, which zone tab is showing, what is typed in
//! the filter — and derives every row from `(&PlayerView, &Interaction)` the
//! way [`BoardModel`](crate::BoardModel) derives lanes from a view. Two
//! copies of a selection cannot disagree if there is only one.

pub mod chips;
mod field;
pub mod figures;
mod follow;
pub mod frame;
pub mod group;
pub mod habit;
pub mod helper;
mod hidden;
mod order;
mod place;
pub mod reading;
mod row;
mod rows;
pub mod seen;
mod shown_hands;
pub mod spot;
mod zone;

pub use group::{Group, Heading, Line};
pub use hidden::Secret;
pub use order::{SortKey, ViewMode, grid_across};
pub use place::Placement;
pub use row::{BrowseRow, Edge, Names, RowMarks, RowStanding};
pub use rows::FEW;
pub use zone::BrowseZone;

use zone::{seats_from, zones_of};

use baylee_core::color::Color;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_view::{PlayerView, PublicObject};
use std::collections::BTreeSet;

use crate::cardquery::{Colors, Facts, Flag, Query, Surface};
use crate::images::{ArtSize, ImageKey};
use crate::interaction::Interaction;

/// Whether the sheet is showing, and — while it is — *whose doing* that is.
///
/// The second half is what lets the sheet shut itself when the search that
/// opened it is answered: a fetchland puts the library on screen, the player
/// picks a land, and the sheet has nothing left to say. A panel the player
/// opened by hand is never closed by anything but their hand.
///
/// States rather than flags, and not only because clippy counts bools: "shut
/// but opened for a choice" is not a state, and a pair of booleans is a type
/// that can spell it.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum Opening {
    /// Not showing.
    #[default]
    Shut,
    /// The player opened it and the player closes it.
    ByHand,
    /// The client opened it for cards being shown, which ask nothing: the
    /// player may put it away, and it goes with the cards.
    Shown,
    /// The client opened it for a question, and takes it away with the
    /// question.
    ForChoice,
    /// A question's sheet the player has put aside to look at the table: a
    /// bar stands for it, the answer built so far waits, and nothing answers
    /// until it is open again ([`crate::guard`]).
    PutAside,
}

/// The panel's own state — what the player has said about it, nothing more.
#[derive(Clone, Default, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts about the sheet, each with its own reader"
)]
pub struct Browser {
    /// The hidden cards, for an administrator who follows the game unseen.
    hidden: Option<std::sync::Arc<baylee_view::AdministratorView>>,
    /// A mixed choice sheet must not hide the offered battlefield answers.
    obscured_battlefield: bool,
    open: Opening,
    /// Which zones are ticked, and **empty means every one of them**.
    ///
    /// A set rather than the `Option<BrowseZone>` this was, because the owner
    /// asked on 14.09.2026 for a checkbox at the start of each zone's name so
    /// that ticking several *merges* them. The empty set is not a fourth
    /// state to remember: it is what "Alle" means, so unticking the last zone
    /// lands back on everything instead of on a panel showing nothing, and
    /// there is no arrangement of ticks the model cannot spell.
    ///
    /// A `BTreeSet` and not a `HashSet` for the reason [`BrowseZone`]'s `Ord`
    /// exists: the tab order is the panel's first structure, and a set that
    /// iterated in a different order every run would be a third opinion about
    /// it.
    tabs: BTreeSet<BrowseZone>,
    /// The tab the *question* pins, when every card it offers is in one zone.
    ///
    /// Beside `tabs` rather than inside it because the two answer different
    /// questions: `tabs` is what is showing, `locked` is whether the player
    /// may change it. A search puts seven library cards on the sheet and the
    /// graveyard beside them has nothing to do with the question — so the
    /// other tabs are drawn and are not buttons, which is the owner's
    /// "ausgrauen" said in state.
    locked: Option<BrowseZone>,
    /// Another pile looked at while a question pins its own. It is to be
    /// read, never to be answered from, and one press leads back.
    peek: Option<BrowseZone>,
    /// The kind of the question the sheet is up for
    /// ([`habit::kind_name`]), and whether what the player likes for it is
    /// still to be laid out.
    kind: (Option<String>, bool),
    /// Where the keyboard stands ([`spot`]).
    spot: Option<spot::Spot>,
    /// The search box, and a whole field rather than a string.
    ///
    /// It used to be a `String` that keystrokes were pushed onto and popped
    /// off, which is a field with no caret, no selection, no arrow keys and
    /// no paste — and the owner named the lobby's boxes as the thing this one
    /// should be. It is the same [`crate::textbuf::TextBuffer`] those use, so
    /// the client has one answer to what a text field does and both places
    /// give it.
    ///
    /// The box and its builder are the deck builder's and the name chooser's
    /// ([`crate::cardsearch`]). While the builder is open the box has no
    /// caret, and a tap in it closes the builder and takes the caret back.
    search: crate::cardsearch::SearchBox,
    sort: SortKey,
    descending: bool,
    /// The order the player browses in, while a question is read in its own
    /// ([`reading`]). It comes back with the question's end.
    browsing_order: Option<(SortKey, bool)>,
    /// The player asked to see the cards the question does not offer, though
    /// there are many.
    others_shown: bool,
    /// Whether every chip over the list is shown ([`chips`]).
    every_chip: bool,
    /// How many own turns the statistics look ahead, while they are open
    /// ([`figures`]).
    figures: Option<u8>,
    /// The assistant beside the list.
    helper: helper::Helper,
    /// The card whose chances they count beside the lands'.
    pointed: Option<ObjectId>,
    typing: bool,
    typing_epoch: u64,
    /// The cards the engine was showing this seat the last time a view came
    /// in — the memory [`Self::saw_reveal`] needs to spot a *new* one.
    ///
    /// Ids and not a count, because a reveal that ends and another that
    /// begins in the same frame is two reveals and the same length.
    looking_seen: Vec<ObjectId>,
    /// The cards of this search that were found often before, in the order
    /// they stand in ([`crate::searched::offered`]).
    often: Vec<(ObjectId, u16)>,
    /// What the player had ticked in the sheet they had open by hand when cards
    /// shown to them took it over ([`Self::saw_reveal`]). Those cards may turn
    /// out to be an offer and no question, and then it is theirs again.
    under_reveal: Option<BTreeSet<BrowseZone>>,
}

impl Browser {
    /// A closed browser showing everything.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the panel is showing.
    #[must_use]
    pub fn is_open(&self) -> bool {
        !matches!(self.open, Opening::Shut | Opening::PutAside)
    }

    /// The zones that are ticked. Empty is "Alle", and means every one.
    ///
    /// Read by the renderer to draw the boxes and by the redraw gate to tell
    /// one arrangement of ticks from another. Ask [`Self::shows`] rather than
    /// this when the question is "does this zone's list appear": the empty
    /// set answers that differently from how it reads.
    #[must_use]
    pub const fn ticked(&self) -> &BTreeSet<BrowseZone> {
        &self.tabs
    }

    /// Whether this zone's box carries a tick.
    #[must_use]
    pub fn is_ticked(&self, zone: BrowseZone) -> bool {
        self.tabs.contains(&zone)
    }

    /// Whether nothing is ticked, which is what "Alle" says.
    #[must_use]
    pub fn shows_every_zone(&self) -> bool {
        self.tabs.is_empty()
    }

    /// Whether this zone's cards are in the list.
    ///
    /// The one place the empty set's meaning lives. Every reader that wants
    /// "is this zone being listed" goes through here, so a ticked set and a
    /// merged list cannot disagree about what "Alle" is.
    ///
    /// A library and a sideboard an administrator is shown are listed only
    /// when they are asked for: eight libraries are eight hundred cards.
    #[must_use]
    pub fn shows(&self, zone: BrowseZone) -> bool {
        if let Some(peek) = self.peek {
            return peek == zone;
        }
        self.tabs.contains(&zone) || (self.tabs.is_empty() && !zone.is_hidden())
    }

    /// The one pile the list shows, when it shows one alone.
    #[must_use]
    pub fn alone(&self) -> Option<BrowseZone> {
        self.peek
            .or_else(|| self.tabs.first().copied().filter(|_| self.tabs.len() == 1))
    }

    /// The pile looked at beside the one a question is about.
    #[must_use]
    pub const fn peek(&self) -> Option<BrowseZone> {
        self.peek
    }

    /// Back to the pile the question is about. Whether another was looked at.
    pub const fn back_to_the_question(&mut self) -> bool {
        self.peek.take().is_some()
    }

    /// What the player's arrangement of the sheet is remembered under: the
    /// question's kind, or [`habit::LOOKING`].
    #[must_use]
    pub fn habit(&self) -> &str {
        let asked = self.answering().then_some(self.kind.0.as_deref()).flatten();
        asked.unwrap_or(habit::LOOKING)
    }

    /// Whether a question has opened the sheet since this was last asked, so
    /// that it is laid out as the player likes it for that kind.
    pub const fn opens_anew(&mut self) -> bool {
        std::mem::replace(&mut self.kind.1, false)
    }

    /// Whether [`Self::opens_anew`] would say so.
    #[must_use]
    pub const fn is_new(&self) -> bool {
        self.kind.1
    }

    /// Whether `zone` holds a card the question offers.
    #[must_use]
    pub fn offers_from(
        &self,
        zone: BrowseZone,
        view: &PlayerView,
        interaction: Option<&Interaction>,
    ) -> bool {
        if let Some(only) = self.locked {
            return only == zone;
        }
        interaction.is_some_and(|it| {
            let offered = it.selectable();
            zone::objects_in(view, zone)
                .iter()
                .any(|card| offered.contains(&card.id))
        })
    }

    /// The tab the pending question pins, when it pins one.
    ///
    /// The renderer draws every other tab and makes none of them a button.
    /// Drawn rather than hidden: a tab that vanished would say the graveyard
    /// is empty, and what is true is that it is not part of *this* question.
    #[must_use]
    pub fn locked(&self) -> Option<BrowseZone> {
        self.locked
    }

    /// Whether a *question*, or cards being shown, put the sheet on screen
    /// and not the player.
    ///
    /// It decides where the sheet stands ([`Self::placement`]) and whether it
    /// can be dragged at all — a sheet the player did not arrange is not
    /// furniture. It does **not** decide the dim; see [`Self::dims_the_table`]
    /// for why that is a narrower question than this one.
    #[must_use]
    pub fn for_choice(&self) -> bool {
        self.open == Opening::Shown || self.answering()
    }

    /// Whether the sheet belongs to a question, open or put aside.
    #[must_use]
    pub fn answering(&self) -> bool {
        matches!(self.open, Opening::ForChoice | Opening::PutAside)
    }

    /// Whether a question's sheet has been put aside. Nothing is answered
    /// until it is open again.
    #[must_use]
    pub fn is_put_aside(&self) -> bool {
        self.open == Opening::PutAside
    }

    /// Opens the question's sheet again exactly as it was put aside. Returns
    /// whether there was one.
    pub fn bring_back(&mut self) -> bool {
        let aside = self.is_put_aside();
        if aside {
            self.open = Opening::ForChoice;
        }
        aside
    }

    /// Whether the table behind the sheet should go dark.
    ///
    /// The owner's W2, and the predicate is [`Self::locked`] rather than
    /// [`Self::for_choice`]. A question opens this sheet whenever any of its
    /// answers is somewhere the table cannot show — which is not the same as
    /// *every* answer being in here. A `ChooseCards` that spans the cards
    /// being revealed and the player's own hand opens the sheet `ForChoice`
    /// and locks no tab, and a dim on that question would darken the hand the
    /// player has to click. `locked` is already the stronger claim — one zone
    /// holds every option — so it is the one that says "there is nothing else
    /// to do".
    ///
    /// A reveal with no choice attached is `ForChoice` too and locks nothing,
    /// which falls out the same way and is right for the same reason: cards
    /// being shown are not a question, and nothing is waiting on the player.
    #[must_use]
    pub fn dims_the_table(&self) -> bool {
        self.is_open() && self.locked.is_some()
    }

    /// Whether this sheet is where the pending question gets answered.
    ///
    /// Two surfaces can draw a Confirm for one question — the dialog's own
    /// footer and the prompt slip's answer row — and for a `ChooseCards` they
    /// both did, so the player was shown the same button twice, in two
    /// places, and had to work out whether the two meant the same thing. They
    /// do. The dialog's is the one to keep: §6 of the table design says a
    /// dialog is a place you *work*, and the footer stands under the rows the
    /// answer is made of. This is the single predicate both surfaces read —
    /// the sheet draws its tally and its footer exactly when it is true, and
    /// the slip draws no answers exactly then.
    ///
    /// It is [`Self::for_choice`] and **not** [`Self::dims_the_table`]: a
    /// choice whose answers span this sheet and the player's hand is still
    /// sent from here, there being nowhere else to send it from, even though
    /// the table behind it stays lit.
    ///
    /// And it is narrower than the interaction's own [`Interaction::bounds`],
    /// which is what the footer read before: a graveyard opened **by hand**
    /// while the engine is asking about the battlefield is not that question's
    /// dialog, and it grew a tally and a Confirm for a question none of its
    /// rows could answer.
    #[must_use]
    pub fn answers_here(&self, interaction: Option<&Interaction>) -> bool {
        self.for_choice() && interaction.is_some_and(|it| it.is_mine() && it.bounds().is_some())
    }

    /// Where the sheet stands this time.
    ///
    /// A sheet the player opened is where they last dragged it, because that
    /// is what dragging it means. A sheet a *question* opened is **centred,
    /// every time**, and never reads the store at all.
    ///
    /// That second rule is the owner's W1, and the measurement says why a
    /// clamp was not enough: the remembered rectangle was 854 wide at
    /// `left: 437`, which is centred in a 1728-pixel band and 164 pixels left
    /// of centre in the 2056-pixel one it was drawn in. [`Placement::fit`]
    /// brings a rectangle *inside* a band and has no opinion about the middle
    /// of it, so a placement remembered from a smaller window stays where it
    /// was and simply looks misplaced. Nobody dragged that sheet anywhere; it
    /// was put there by a window that is not this one.
    #[must_use]
    pub fn placement(&self, band: (f32, f32), stored: Option<Placement>) -> Placement {
        self.placement_holding(band, stored, f32::INFINITY)
    }

    /// The same, but no higher than `most`: what the cards in it need.
    #[must_use]
    pub fn placement_holding(
        &self,
        band: (f32, f32),
        stored: Option<Placement>,
        most: f32,
    ) -> Placement {
        if self.for_choice() {
            return Placement::centred_holding(band, most);
        }
        // Its head stays where it is from pile to pile, however many cards
        // each has.
        let place = stored.unwrap_or_else(|| Placement::centred(band));
        Placement {
            height: place.height.min(most),
            ..place
        }
        .fit(band)
    }

    /// A small complete target offer needs selection controls, not browser tools.
    /// Mixed player/card offers and any hidden or filtered-out option keep the full browser.
    #[must_use]
    pub fn compact_targets(&self, view: &PlayerView, interaction: Option<&Interaction>) -> bool {
        let Some(it) = interaction.filter(|_| self.answers_here(interaction)) else {
            return false;
        };
        let baylee_engine::choice::Pending::ChooseTargets {
            options,
            player_options,
            ..
        } = it.pending()
        else {
            return false;
        };
        if options.is_empty()
            || options.len() > 4
            || !player_options.is_empty()
            || !self.filter().is_empty()
            || self.builder().is_some()
        {
            return false;
        }
        let mut rows = self.rows(view, Some(it), Names::projected());
        rows.retain(|row| row.standing.selectable);
        rows.len() == options.len()
            && options
                .iter()
                .all(|id| rows.iter().any(|row| row.id == *id))
    }

    /// Opens the panel on every zone.
    pub fn open(&mut self) {
        self.open = Opening::ByHand;
    }

    /// Opens the panel on one zone — what a tap on a pile does.
    ///
    /// Refused while the panel is holding a question, for the reason
    /// [`Self::show`] gives and one harder half: this is the only door that
    /// writes the ticks without asking the lock, and it also turns a
    /// `ForChoice` opening into a by-hand one — which takes the sheet away
    /// from the question it was opened for, so `answers_here` goes false and
    /// the question's own keys stop working on a dialog that is still on the
    /// screen. A tap that lands on a pile while a search is standing open is
    /// not a request to abandon the search.
    ///
    /// It **replaces** the ticks rather than adding one: a tap on a pile says
    /// "show me that pile", and a pile quietly joining a merge the player
    /// built earlier would be answering a question nobody asked.
    pub fn open_at(&mut self, zone: BrowseZone) {
        if self.for_choice() {
            return;
        }
        self.open = Opening::ByHand;
        self.tabs = std::iter::once(zone).collect();
    }

    /// What the tray's own button does: puts the sheet up, or puts it away.
    ///
    /// A sheet the player opened is put away and comes back as it was, with
    /// its ticks, its filter and its placement. A question's sheet is put
    /// **aside** and comes back by the same press: no way of leaving it is an
    /// answer, and none of them loses what was chosen.
    pub fn toggle_by_hand(&mut self) {
        match self.open {
            Opening::Shut => self.open(),
            Opening::PutAside => self.open = Opening::ForChoice,
            Opening::ByHand | Opening::Shown | Opening::ForChoice => self.put_down(),
        }
    }

    /// What `Escape`, the `✕`, the controller's back button and a press
    /// beside the sheet do to it: its own sheet is closed, a question's is
    /// put aside. The one door for all of them, so none can come to mean
    /// something else.
    pub fn put_down(&mut self) {
        match self.open {
            Opening::Shut | Opening::PutAside => {}
            Opening::ByHand | Opening::Shown => self.close(),
            Opening::ForChoice => {
                self.stop_typing();
                self.peek = None;
                self.open = Opening::PutAside;
            }
        }
    }

    /// Closes the panel, keeping the tab and filter for the next time.
    pub fn close(&mut self) {
        let was_choice = self.for_choice();
        self.open = Opening::Shut;
        self.typing = false;
        self.forget_helper();
        self.reads_as_before();
        // The lock belongs to the question, and the question is over. Kept
        // any longer it would pin the next sheet the player opened by hand to
        // a zone chosen by something that has already been answered.
        if was_choice || self.locked.is_some() {
            self.tabs.clear();
        }
        self.locked = None;
        self.peek = None;
        self.spot = None;
    }

    /// Shows one zone alone, or every zone when given `None`.
    ///
    /// While a question has pinned its pile another one is only looked at
    /// ([`Self::peek`]), and the pinned one, or a second press on the other,
    /// leads back.
    pub fn show(&mut self, tab: Option<BrowseZone>) {
        if self.locked.is_none() {
            self.tabs = tab.into_iter().collect();
        } else {
            self.peek = tab.filter(|zone| self.locked != Some(*zone) && self.peek != Some(*zone));
        }
    }

    /// Ticks a zone's box, or unticks it — which is what merges two piles into
    /// one list.
    ///
    /// Unticking the last one leaves the empty set, and the empty set is
    /// "Alle": there is no way to arrive at a panel showing nothing, and no
    /// rule about a minimum to remember, because [`Self::shows`] is where the
    /// meaning of empty lives.
    ///
    /// Refused while a question has pinned a tab, for [`Self::show`]'s reason.
    pub fn tick(&mut self, zone: BrowseZone) {
        if self.locked.is_some() {
            return;
        }
        if !self.tabs.remove(&zone) {
            self.tabs.insert(zone);
        }
    }

    /// Every zone with something in it, in tab order.
    ///
    /// The viewing seat's own piles come before its opponents', because a
    /// player looking for a card is usually looking in their own graveyard.
    #[must_use]
    pub fn zones(&self, view: &PlayerView) -> Vec<BrowseZone> {
        let mut zones = zones_of(view);
        if self.hidden.is_some() {
            for seat in seats_from(view) {
                for zone in self.hidden_zones(seat) {
                    if !zones.contains(&zone) {
                        zones.push(zone);
                    }
                }
            }
        } else {
            zones.extend(
                seats_from(view)
                    .into_iter()
                    .filter(|seat| !zone::known_top(view, *seat).is_empty())
                    .map(BrowseZone::KnownTop),
            );
        }
        if self.for_choice() && self.obscured_battlefield {
            zones.push(BrowseZone::Battlefield);
            zones.sort_unstable();
        }
        zones
    }
}

#[cfg(test)]
mod tests;
