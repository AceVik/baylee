//! A question put aside: what the client may do while one waits, and what
//! brings it back (`docs/client/zones.md` §"While a question waits").
//!
//! The decision itself is [`guard`]'s. This is what it reads off the table,
//! how a player is told, and the few things the table remembers of a question
//! the player is not looking at.

#[allow(clippy::wildcard_imports)] // the crate root's own vocabulary
use super::*;
use baylee_client_core::guard::{Held, Standing};
use baylee_view::{LogEvent, LogTail};

pub mod restart;

/// How long before the clock runs out a question put aside opens by itself,
/// in seconds.
pub const REOPENS_AT: f32 = 10.0;

/// What is remembered of the question standing beyond the answer built for
/// it. A new question starts with none of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Aside {
    /// Which question this is of, counted at this table: an answer kept over a
    /// new view keeps its number.
    pub question: u32,
    /// It has opened by itself once, in its last seconds. A player who puts
    /// it aside again after that means it.
    pub reopened: bool,
    /// The player said "none of them" once and was asked whether they mean
    /// it, with this many cards chosen: choosing one takes the asking back
    /// ([`Duel::none_is_asked`]).
    pub none_asked: Option<usize>,
    /// The last reason that was given for something staying as it is, with
    /// this many cards chosen: with another number it is no reason any more
    /// ([`let_a_reason_go`]).
    pub said: Option<(Phrase, usize)>,
    /// How often something was refused because the question waits: the bar
    /// answers each with one flash of its rim.
    pub knocks: u32,
}

/// Takes a reason away once the choice it was given about is another: "no more
/// than three" is not true of two.
pub fn let_a_reason_go(mut duel: ResMut<Duel>) {
    let Some((said, chosen)) = duel.aside.said else {
        return;
    };
    let now = duel.interaction.as_ref().map(Interaction::pick_count);
    if now == Some(chosen) {
        return;
    }
    duel.aside.said = None;
    // A question that is gone took nothing back.
    if now.is_some() && duel.last_error == Some(Refusal::Said(said)) {
        duel.last_error = None;
    }
}

/// The last line of this seat's log that says the house answered for it: its
/// number, and how often it has happened in a row (equal lines fold into
/// one).
///
/// It is how two questions that read alike are told apart: a clock that ran
/// out answers one, and the next may offer the same cards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct AnsweredFor {
    line: u64,
    times: u32,
}

impl AnsweredFor {
    /// The last such line in `tail` about one of the players `about` names.
    fn of(tail: &LogTail, about: impl Fn(PlayerId) -> bool) -> Option<Self> {
        tail.entries
            .iter()
            .enumerate()
            .rev()
            .find_map(|(at, entry)| match entry.event {
                LogEvent::TimedOut { player, .. } | LogEvent::StandIn { player }
                    if about(player) =>
                {
                    Some(Self {
                        line: u64::from(tail.from) + at as u64 + 1,
                        times: entry.repeat,
                    })
                }
                _ => None,
            })
    }
}

impl Duel {
    /// What the door reads before an action leaves ([`guard::admits`]).
    #[must_use]
    pub fn standing(&self) -> Standing<'_> {
        let asked = self.interaction.as_ref();
        Standing {
            question: asked.map(Interaction::pending),
            mine: asked.is_some_and(Interaction::is_mine),
            casting: self.view.as_ref().is_some_and(|v| v.casting.is_some()),
            owed: self.view.as_ref().is_some_and(|v| v.owed.is_some()),
            put_aside: self.question_is_aside(),
            answered: asked.is_some_and(Interaction::is_sent),
        }
    }

    /// The answer being built, for a hand that changes it; `None` while the
    /// question is put aside, because nobody changes a choice they do not
    /// see.
    ///
    /// The other half of [`Self::submit`]'s door: what goes through here is
    /// every press, key and gesture on an answer
    /// (`input::tests::guard::the_input_changes_an_answer_through_one_door`).
    pub fn building(&mut self) -> Option<&mut Interaction> {
        if self.question_is_aside() {
            return None;
        }
        self.interaction.as_mut()
    }

    /// Whether "none of them" stands asked back: the next press of it is the
    /// answer.
    #[must_use]
    pub fn none_is_asked(&self) -> bool {
        self.aside.none_asked.is_some()
            && self.aside.none_asked == self.interaction.as_ref().map(Interaction::pick_count)
    }

    /// Whether "none of them" may leave. In the dialog the first press asks
    /// back where there was a card to take, once, and the second one means
    /// it. Where the word on the button names what happens instead (a draw
    /// that is not dredged), it is an answer like any other.
    pub(crate) fn means_none(&mut self) -> bool {
        use baylee_engine::choice::ChoicePrompt;
        let asks_back = self.browser.answers_here(self.interaction.as_ref())
            && self.interaction.as_ref().is_some_and(|asked| {
                asked.nothing_answer().is_some()
                    && !matches!(
                        asked.pending(),
                        Pending::ChooseCards {
                            prompt: ChoicePrompt::Dredge | ChoicePrompt::CastFaceDown { .. },
                            ..
                        }
                    )
            });
        if !asks_back || self.none_is_asked() {
            return true;
        }
        self.aside.none_asked = self.interaction.as_ref().map(Interaction::pick_count);
        self.last_error = None;
        false
    }

    /// The player was asked whether they mean "none of them", and does not.
    pub fn takes_none_back(&mut self) {
        self.aside.none_asked = None;
    }

    /// The game refused the answer that had left: its question stands, and
    /// is asked again with the choice as it was, to be put right.
    pub(crate) fn take_back_the_answer(&mut self) {
        if self.interaction.is_none()
            && let Some(mut answer) = self.in_flight.take()
        {
            answer.take_back_sent();
            self.kept_draft = Some(answer);
        }
    }

    /// Drops what waits to be sent, which never left: the question it would
    /// have answered is the player's again.
    pub(crate) fn drop_the_outbox(&mut self) {
        let answer = self.outbox.iter().any(crate::answers_the_question);
        self.outbox.clear();
        self.seat_settings_outbox.clear();
        if answer && let Some(asked) = self.interaction.as_mut() {
            asked.take_back_sent();
        }
    }

    /// Says why something stays, in one sentence, where there is one.
    pub fn say_held(&mut self, held: Held) {
        if let Some(sentence) = held.sentence() {
            self.last_error = Some(Refusal::Said(sentence));
            let asked = self.interaction.as_ref();
            self.aside.said = asked.map(|asked| (sentence, asked.pick_count()));
            self.aside.knocks = self.aside.knocks.wrapping_add(1);
        }
    }

    /// Whether the turn may not be skipped on now because a question waits;
    /// the player is told so.
    pub(crate) fn rests_from_skipping(&mut self) -> bool {
        let held = self.standing().skipping();
        if let Some(held) = held {
            self.say_held(held);
        }
        held.is_some()
    }

    /// Whether the question standing is put aside: its dialog is down to the
    /// bar, or the order of triggers is folded.
    #[must_use]
    pub fn question_is_aside(&self) -> bool {
        self.browser.is_put_aside() || self.triggers_are_folded()
    }

    fn triggers_are_folded(&self) -> bool {
        crate::triggersheet::stands(self)
            && self
                .trigger_sheet
                .as_ref()
                .is_some_and(|sheet| sheet.desk.folded)
    }

    fn fold_the_triggers(&mut self, folded: bool) {
        if let Some(sheet) = self.trigger_sheet.as_mut() {
            sheet.desk.folded = folded;
            sheet.desk.page = baylee_client_core::triggerorder::sheet::Page::Rows;
        }
    }

    /// `Esc`, the sheet's own button, the controller's back button and a
    /// press beside it: a sheet the player opened is closed, a question's is
    /// put aside with everything chosen so far.
    pub fn put_the_sheet_down(&mut self) {
        self.aside.none_asked = None;
        if crate::triggersheet::stands(self) {
            self.fold_the_triggers(true);
            return;
        }
        if self.browser.answering() {
            self.take_over();
        }
        if self.browser.answering() {
            // The cursor may stand on a row that is about to be out of sight.
            self.hovered = None;
            self.hovered_at = None;
        }
        self.browser.put_down();
    }

    /// Opens the question that was put aside again, exactly as it was.
    /// Returns whether there was one.
    pub fn bring_the_question_back(&mut self) -> bool {
        if self.triggers_are_folded() {
            self.fold_the_triggers(false);
            return true;
        }
        self.browser.bring_back()
    }

    /// `Esc` in front of the dialog, with a card of an arrangement taken up:
    /// the card is let go of, and nothing else moves.
    pub(crate) fn let_go_of_the_held(&mut self) -> bool {
        let holds = self
            .interaction
            .as_ref()
            .and_then(Interaction::arrangement)
            .is_some_and(|arrangement| arrangement.held().is_some());
        if holds && let Some(asked) = self.building() {
            asked.cancel();
            return true;
        }
        false
    }

    /// The one key and the one button that do both.
    pub fn toggle_the_sheet(&mut self) {
        if self.bring_the_question_back() {
            return;
        }
        if self.browser.is_open() {
            self.put_the_sheet_down();
        } else {
            self.browser.toggle_by_hand();
        }
    }

    /// Hears whether the house has answered for this seat, or for a player it
    /// decides for, since the last time it was asked: its clock ran out, or
    /// it was gone. What was being built then belongs to a question that is
    /// over, and the next one starts afresh however alike it reads.
    ///
    /// Read before the view and the question of the same telling, and by the
    /// line's own number, so a log told again from its first line says
    /// nothing new.
    pub(crate) fn hear_who_answered(&mut self, tail: &LogTail, me: PlayerId) {
        let subject = self
            .interaction
            .as_ref()
            .or(self.kept_draft.as_ref())
            .map(Interaction::subject);
        let last = AnsweredFor::of(tail, |player| player == me || Some(player) == subject);
        let Some(last) = last.filter(|last| *last > self.answered_for) else {
            return;
        };
        self.answered_for = last;
        self.kept_draft = None;
        if let Some(asked) = self.interaction.as_mut() {
            asked.mark_sent();
        }
    }
}

/// Opens a question put aside when its clock is nearly out, once.
///
/// The player may put it aside again; it does not come back a second time.
pub fn reopen_in_time(mut duel: ResMut<Duel>) {
    let due = duel.question_is_aside()
        && !duel.aside.reopened
        && duel.clock.left().is_some_and(|left| left <= REOPENS_AT);
    if due {
        duel.aside.reopened = true;
        duel.bring_the_question_back();
    }
}
