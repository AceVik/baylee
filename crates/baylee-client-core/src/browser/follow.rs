//! How the panel answers a question being asked and cards being shown: when
//! it opens by itself, on which zone, and when it goes again.

use super::zone::{objects_in, zones_of};
use super::{BrowseZone, Browser, Interaction, ObjectId, Opening, PlayerView};
use crate::guard::{InDialog, in_dialog};
use std::collections::BTreeSet;

impl Browser {
    /// Reacts to the choice changing.
    ///
    /// Called at the one point the interaction is replaced, never per frame:
    /// a panel that re-decided every frame whether to be open could not be
    /// closed. A choice that wants the tray opens it; a choice that does not
    /// leaves it exactly as the player left it, and clears the tab so the
    /// next question is not answered through last question's filter.
    ///
    /// The one exception to "leaves it alone" is a sheet this method opened
    /// itself: the question it was opened for has been answered, so it shuts
    /// again. That is the whole of the fetchland's round trip — the search
    /// puts the library on screen, the pick sends, the next question wants
    /// nothing from the sheet and the sheet gets out of the way.
    pub fn follow(&mut self, view: &PlayerView, interaction: Option<&Interaction>) {
        let under_reveal = self.under_reveal.take();
        self.obscured_battlefield = interaction.is_some_and(|it| {
            matches!(
                it.pending(),
                baylee_engine::choice::Pending::ChooseCards { .. }
                    | baylee_engine::choice::Pending::ChooseTargets { .. }
            ) && Self::wanted(view, it)
                && view
                    .battlefield
                    .iter()
                    .any(|object| it.selectable().contains(&object.id))
        });
        // A pile the player ticked can empty — the graveyard they were
        // merging gets exiled whole — and a tick on a zone that no longer
        // exists is a tick nothing draws and nothing can take back. Dropping
        // it here rather than in `rows` keeps one answer to "what is ticked":
        // a set that listed a zone the panel has no chip for would be a state
        // the player could see the effect of and not the cause.
        let alive: BTreeSet<BrowseZone> = self.zones(view).into_iter().collect();
        self.tabs.retain(|zone| alive.contains(zone));
        self.peek = self.peek.filter(|zone| alive.contains(zone));
        // The question the sheet already holds, asked again with a new view:
        // it stands as the player left it, put aside or not, on the tab, in
        // the order and behind the words they chose.
        if self.answering() && interaction.is_some_and(|it| it.is_mine() && it.is_kept()) {
            return;
        }
        self.peek = None;
        self.spot = None;
        if let Some(it) = interaction.filter(|it| Self::wanted(view, it)) {
            self.open = Opening::ForChoice;
            self.kind = (Some(super::habit::kind_name(it.pending())), true);
            self.reads(it.pending());
            self.others_shown = false;
            self.every_chip = false;
            self.figures = None;
            self.forget_helper();
            self.end_compare();
            // Which tab the question itself asks for, before "every zone at
            // once", which is the answer for a question that spans them. It
            // also settles an ordering this used to lose: a reveal arrives as
            // a *view* and `saw_reveal` pins `Looking` on it, then the choice
            // arrives and this ran a frame later and wrote that pin away.
            self.locked = Self::sole_zone(view, it);
            self.tabs = self.locked.into_iter().collect();
            self.search.field.clear();
        } else if self.for_choice() {
            self.end_compare();
            let ticked =
                under_reveal.filter(|_| Self::asks_nothing_of_the_shown(view, interaction));
            if let Some(ticked) = ticked {
                self.reads_as_before();
                self.open = Opening::ByHand;
                self.tabs = ticked;
            } else {
                self.search.field.clear();
                self.close();
            }
        } else if self.open == Opening::ByHand
            && interaction.is_some_and(|it| {
                it.is_mine()
                    && matches!(
                        it.pending(),
                        baylee_engine::choice::Pending::ChooseTargets { .. }
                    )
            })
        {
            // This seat is asked for targets the sheet does not hold: the
            // answer is on the table, and a sheet opened by hand kept the
            // keyboard in its filter box, so `Space` typed a blank instead
            // of reaching the target (QA 07.12.2026: Reassembling Skeleton
            // out of the graveyard, then Murder). The sheet stays, as the
            // player's own always does; the keyboard goes to the question.
            self.locked = None;
            self.stop_typing();
        } else {
            self.locked = None;
        }
    }

    /// The one zone every card this question offers is in, when there is one.
    ///
    /// `None` the moment the offer reaches two zones — or reaches the table
    /// or the hand, which the sheet does not draw at all: a question that can
    /// be answered by clicking a permanent must not pin the sheet to the
    /// pile it *also* offers, because the tabs would then be claiming the
    /// permanent is not an answer.
    fn sole_zone(view: &PlayerView, interaction: &Interaction) -> Option<BrowseZone> {
        if Self::private_cast_choice(interaction) || Self::about_the_shown(view, interaction) {
            return Some(BrowseZone::Looking);
        }
        if !view.trigger_order.is_empty() {
            return Some(BrowseZone::Stack);
        }
        let mut only = None;
        // The battlefield is a tab only while its offered permanents are
        // obscured (`follow`), so it is looked in only after every pile.
        let zones: Vec<BrowseZone> = zones_of(view)
            .into_iter()
            .chain(
                Self::offers_what_lies_under(view, interaction).then_some(BrowseZone::Battlefield),
            )
            .collect();
        for id in interaction.selectable() {
            let found = zones.iter().copied().find(|zone| {
                objects_in(view, *zone)
                    .iter()
                    .any(|object| object.id == *id)
            })?;
            match only {
                None => only = Some(found),
                Some(zone) if zone == found => {}
                Some(_) => return None,
            }
        }
        only
    }

    /// Reacts to a *view* arriving, which is a different event.
    ///
    /// [`Self::follow`] answers a question being asked; this answers cards
    /// being **shown**. `looking_at` can fill up with no choice attached at
    /// all — a reveal, the top of a library turned over — and those cards
    /// live in no zone the seat can otherwise see, so the sheet is the only
    /// surface in the client that draws them. Until the pile chips were
    /// removed there was a button standing above the board that would open
    /// it; now the reveal opens it itself.
    ///
    /// Edge-triggered on the ids, for the reason `follow` gives about
    /// per-frame decisions: a panel re-deciding every frame whether to be
    /// open could not be closed. So it opens on the frame a reveal *becomes*
    /// something else and leaves the player alone afterwards — and a reveal
    /// that ends and another that begins is two openings, which a length
    /// comparison would have merged into none.
    pub fn saw_reveal(&mut self, view: &PlayerView) {
        self.compare_what_is_there(view);
        // Sorted, because *which* cards is the trigger and their order is
        // not: a scry re-sends the same cards rearranged, and a sheet the
        // player had closed would reopen itself under their hand halfway
        // through putting them in order.
        let mut now: Vec<ObjectId> = view.looking_at.iter().map(|o| o.id).collect();
        now.sort_unstable();
        if now != self.looking_seen {
            if now.is_empty() {
                // The reveal is over. A sheet that opened itself for it has
                // nothing left to draw — `BrowseZone::Looking` is not even a
                // tab any more — so it shuts, on the same edge it opened on.
                if self.for_choice() {
                    self.close();
                }
            } else {
                self.under_reveal = (self.open == Opening::ByHand).then(|| self.tabs.clone());
                self.open = Opening::Shown;
                // Alone, and not added to whatever the player had ticked: the
                // cards being shown are the event, and a reveal landing inside
                // a merge of two graveyards would be a reveal nobody could
                // find.
                self.tabs = std::iter::once(BrowseZone::Looking).collect();
            }
            self.looking_seen = now;
        }
    }

    /// Whether this choice needs the tray at all.
    ///
    /// Which kinds of question can is [`in_dialog`]'s list; this reads the
    /// moment. A choice of cards wants it where the engine offered an object
    /// that is neither on the battlefield nor in this seat's hand — the two
    /// places a client can already click.
    #[must_use]
    pub fn wanted(view: &PlayerView, interaction: &Interaction) -> bool {
        if !interaction.is_mine() {
            return false;
        }
        match in_dialog(interaction.pending()) {
            InDialog::Never => false,
            InDialog::Always => true,
            InDialog::AboutShownCards => Self::about_the_shown(view, interaction),
            InDialog::WhereItsCardsLie => {
                Self::about_the_shown(view, interaction)
                    || Self::offers_what_lies_under(view, interaction)
                    || interaction.selectable().iter().any(|id| {
                        !view.battlefield.iter().any(|o| o.id == *id)
                            && !view.hand.iter().any(|h| h.id == *id)
                    })
            }
        }
    }

    /// Whether a card question offers a permanent attached to another: an
    /// Aura, an Equipment or a Fortification the table lays under its host
    /// (#305), a sliver of it or nothing at all, so the table cannot be
    /// where it is chosen. Akiri, Fearless Voyager asks for "an Equipment
    /// from a creature you control", and every answer lay folded under its
    /// creature with no list to pick from (15.12.2026). Such a question
    /// opens the sheet with the offered permanents as its rows where the
    /// table cannot answer it: every card offered lies under a host, or a
    /// host carries two offered cards, or a host is offered as well as a
    /// card under it. One offered card under a host that is not offered,
    /// beside permanents that stand on their own, stays on the table: a
    /// click on the host is a click on it (`input::activation::answer_with`).
    /// A target question has its own list in the drawer and stays there.
    fn offers_what_lies_under(view: &PlayerView, interaction: &Interaction) -> bool {
        if !matches!(
            interaction.pending(),
            baylee_engine::choice::Pending::ChooseCards { .. }
        ) {
            return false;
        }
        let offered = interaction.selectable();
        let hosts: Vec<ObjectId> = offered
            .iter()
            .filter_map(|id| {
                view.battlefield
                    .iter()
                    .find(|o| o.id == *id)
                    .and_then(|o| o.attached_to)
            })
            .collect();
        if hosts.is_empty() {
            return false;
        }
        let all_under = hosts.len() == offered.len();
        let crowded = hosts
            .iter()
            .any(|host| offered.contains(host) || hosts.iter().filter(|h| *h == host).count() > 1);
        all_under || crowded
    }

    /// Private cast offers need their receipt and explicit cast/decline controls,
    /// even when the eligible cards are already visible in the local hand.
    fn private_cast_choice(interaction: &Interaction) -> bool {
        matches!(
            interaction.pending(),
            baylee_engine::choice::Pending::ChooseCards {
                prompt: baylee_engine::choice::ChoicePrompt::CastFaceDown { .. }
                    | baylee_engine::choice::ChoicePrompt::CommandCard,
                ..
            }
        )
    }

    /// Whether the seat has priority and is shown cards: ones from outside the
    /// game that a permission lets it play (The Holodeck). They ask nothing, so
    /// no sheet opens for them; the player looks them up like a pile.
    #[must_use]
    pub fn offers_the_shown(view: &PlayerView, interaction: Option<&Interaction>) -> bool {
        !view.looking_at.is_empty()
            && !Self::shows_the_cast(view)
            && interaction.is_some_and(|it| it.is_mine() && it.legal_actions().is_some())
    }

    /// Whether the one card shown is the card the seat is casting. A card cast
    /// from outside the game lies in no zone until it is paid for, so the host
    /// shows it for its name and its price, and no question is about it.
    fn shows_the_cast(view: &PlayerView) -> bool {
        matches!(view.looking_at.as_slice(), [only] if view.casting == Some(only.id))
    }

    /// Whether cards are shown that no question is about, so that no sheet
    /// opens for them.
    #[must_use]
    pub fn asks_nothing_of_the_shown(view: &PlayerView, interaction: Option<&Interaction>) -> bool {
        Self::shows_the_cast(view) || Self::offers_the_shown(view, interaction)
    }

    /// Whether the question is about the cards the seat is being shown
    /// while it names none of them: a pile choice (Fact or Fiction), which
    /// is answered by position. `looking_at` holds only what the seat's own
    /// question is about, so shown cards and nothing to click is exactly
    /// that where the seat is asked something and not only given priority
    /// ([`Self::offers_the_shown`]), and the sheet the reveal opened stays open
    /// under it. Its answer is the shelf's, so the sheet's filter box does not
    /// take the keyboard for it (`input::browser_takes_the_keyboard`).
    #[must_use]
    pub fn about_the_shown(view: &PlayerView, interaction: &Interaction) -> bool {
        interaction.is_mine()
            && interaction.legal_actions().is_none()
            && interaction.selectable().is_empty()
            && !view.looking_at.is_empty()
            && !Self::shows_the_cast(view)
    }
}
