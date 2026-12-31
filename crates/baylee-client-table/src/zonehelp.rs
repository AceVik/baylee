//! What the zone dialog and the account say to each other about the assistant
//! (`docs/client/zones.md` §"The zone dialog").
//!
//! The dialog knows the cards and what the player wrote; the account knows
//! whether Central can be asked, and carries an ask there. This crate reaches
//! no account, so the two meet here: the client crate writes what is offered
//! and what came of an ask, and takes what is wished for. An ask lives as long
//! as the dialog waits for it. A question that ends, or the assistant being
//! shut, calls it off; the dialog put aside does not.

use crate::Duel;
use crate::hud::tray::TrayOrder;
use crate::shellkit::entry::{Editing, Source};
use baylee_client_core::assistant::zone::ZoneAnswer;
use baylee_client_core::assistant::{Ask, MAX_PROMPT_CHARS, SearchPlan, Task, Tier};
use baylee_client_core::browser::helper::Door;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::textbuf::TextBuffer;
use bevy::prelude::*;

/// Under this many seconds on the clock nothing is asked: the answer would
/// come too late.
const TOO_SHORT: u32 = 20;

/// What the account offers, in the player's language.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Offered {
    /// Why words cannot be turned into a filter, where they cannot.
    pub off: Option<Phrase>,
    /// Whether a question about cards can be asked.
    pub cards: bool,
    /// The tiers, quickest first.
    pub tiers: Vec<Tier>,
    /// The one an ask goes out at.
    pub tier: Option<Tier>,
    /// The provider and what is left for today.
    pub via: String,
    /// What the provider is given, while this device has not been told.
    pub privacy: Option<String>,
    /// Why nothing can be asked just now: today's asks are used up, or
    /// another one runs.
    pub hold: Option<Phrase>,
}

impl Default for Offered {
    fn default() -> Self {
        Self {
            off: Some(Phrase::AssistNeedsCentral),
            cards: false,
            tiers: Vec::new(),
            tier: None,
            via: String::new(),
            privacy: None,
            hold: None,
        }
    }
}

/// What the dialog wants of the account.
#[derive(Clone, PartialEq, Eq)]
pub enum Wish {
    /// To ask.
    Ask(Ask),
    /// To call the ask for this off.
    Cancel(Task),
    /// To ask at this tier from now on.
    Tier(Tier),
}

/// What came of an ask.
#[derive(Clone, PartialEq, Eq)]
pub enum Outcome {
    /// A filter.
    Filter(SearchPlan),
    /// Marks on cards, and text.
    Cards(ZoneAnswer),
    /// Central lacks these cards of the ask, and charged nothing.
    Lacks(Vec<u8>),
    /// Nothing; the sentence says why.
    Nothing(Phrase),
}

/// The two meet here.
#[derive(Resource, Default)]
pub struct ZoneHelp {
    /// What the account offers.
    pub offered: Offered,
    /// The seconds so far and the longest it takes, while an ask is out.
    pub progress: Option<(u16, u16)>,
    /// What the dialog wants, oldest first.
    pub wishes: Vec<Wish>,
    /// What came of the ask.
    pub outcome: Option<Outcome>,
    /// The undo and the paste of what is written.
    pub edits: Editing,
    /// The ask that is out.
    out: Option<(u32, Task)>,
}

/// What is written to the assistant is a field like any other.
impl Source for Duel {
    fn buffer(&self) -> &TextBuffer {
        self.browser.helper_field()
    }

    fn focused(&self) -> bool {
        self.browser.writes_to_helper()
    }

    fn place(&mut self, cursor: usize, anchor: Option<usize>) {
        self.browser.write_to_helper();
        self.browser.edit_helper(|text| text.place(cursor, anchor));
    }
}

impl ZoneHelp {
    /// An account that offers this.
    #[cfg(test)]
    pub(crate) fn offering(offered: Offered) -> Self {
        Self {
            offered,
            ..Self::default()
        }
    }

    /// Whether an ask of the dialog's is out for `task`.
    #[must_use]
    pub fn waits_for(&self, task: Task) -> bool {
        self.out.is_some_and(|(_, out)| out == task)
    }

    /// Whether the dialog's ask is out, or something is wished for: the
    /// account has to look.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.out.is_some() || !self.wishes.is_empty()
    }

    fn drop_out(&mut self) {
        if let Some((_, task)) = self.out.take() {
            self.outcome = None;
            self.progress = None;
            self.wishes.push(Wish::Cancel(task));
        }
    }
}

/// Whether advice may be given at this table: every other seat is played by
/// the house, and nobody's rank is at stake. The rule is this client's own,
/// for Central has no eyes on a game (`docs/client/zones.md`
/// §"The assistant beside the list").
#[must_use]
pub fn advice(duel: &Duel) -> bool {
    let (Some(view), Some(statics)) = (duel.view.as_ref(), duel.statics.as_ref()) else {
        return false;
    };
    // A seat nobody named could be anybody's.
    let house = |seat| {
        statics
            .seats
            .iter()
            .any(|it| it.player == seat && it.is_ai && !it.away)
    };
    duel.ranked_clock_running.is_none()
        && view
            .seats
            .iter()
            .filter(|seat| seat.player != view.seat)
            .all(|seat| house(seat.player))
}

/// What the assistant opens for: the cards where it can be asked about them,
/// else the filter where the list has a search box (`boxed`).
#[must_use]
pub fn door(offered: &Offered, boxed: bool) -> Option<Door> {
    if offered.cards {
        return Some(Door::Cards);
    }
    boxed.then_some(Door::Filter)
}

/// Why what is written cannot be sent now.
#[must_use]
pub fn held(duel: &Duel, offered: &Offered) -> Option<Phrase> {
    if offered.hold.is_some() {
        return offered.hold;
    }
    duel.clock
        .shown()
        .is_some_and(|left| left < TOO_SHORT)
        .then_some(Phrase::ZoneHelpShort)
}

/// Brings an answer to the dialog, sends what it asks for, and calls off what
/// it waits for no longer.
pub fn carry(mut duel: ResMut<Duel>, order: Option<Res<TrayOrder>>, mut help: ResMut<ZoneHelp>) {
    let waits = duel.browser.helper_waits();
    if help.edits.pending() {
        let edits = &mut help.edits;
        if duel.browser.writes_to_helper() {
            duel.browser
                .edit_helper(|text| edits.poll(text, MAX_PROMPT_CHARS));
        } else {
            edits.cancel();
        }
    }
    if help.out.is_none() && help.outcome.is_none() && !duel.browser.sends_to_helper() {
        return;
    }
    if help.out.is_some() && help.out != waits {
        help.drop_out();
    }
    if let Some(outcome) = help.outcome.take()
        && help.out.is_some()
    {
        land(outcome, &mut duel, &mut help);
    }
    if !duel.browser.sends_to_helper() || !duel.browser.takes_helper_send() {
        return;
    }
    let door = duel.browser.helper();
    let shut = match door {
        Some(Door::Filter) => help.offered.off,
        Some(Door::Cards) => (!help.offered.cards).then_some(Phrase::AssistNotOffered),
        None => return,
    };
    if help.out.is_some() {
        return;
    }
    if let Some(why) = shut.or_else(|| held(&duel, &help.offered)) {
        duel.browser.helper_failed(why);
        return;
    }
    let advice = advice(&duel);
    let duel = duel.into_inner();
    let (Some(view), Some(statics)) = (duel.view.as_ref(), duel.statics.as_ref()) else {
        return;
    };
    let none = TrayOrder::default();
    let listed = &order.as_deref().unwrap_or(&none).listed;
    let asked = duel.interaction.as_ref();
    if let Some((_, ask)) = duel
        .browser
        .ask_helper(view, statics, asked, listed, advice)
    {
        help.out = duel.browser.helper_waits();
        help.wishes.push(Wish::Ask(ask));
    }
}

fn land(outcome: Outcome, duel: &mut Duel, help: &mut ZoneHelp) {
    match outcome {
        Outcome::Filter(plan) => duel.browser.helper_found(&plan),
        Outcome::Cards(answer) => duel.browser.helper_said(&answer),
        Outcome::Nothing(why) => duel.browser.helper_failed(why),
        Outcome::Lacks(places) => {
            if let Some(ask) = duel.browser.ask_without(&places) {
                help.wishes.push(Wish::Ask(ask));
                return;
            }
        }
    }
    help.out = None;
    help.progress = None;
}

#[cfg(test)]
mod tests;
