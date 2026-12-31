//! What this seat may send while a question stands: the one place that says
//! so (`docs/client/zones.md` §"While a question waits").
//!
//! Every action leaves the client through `Duel::submit`, and `Duel::submit`
//! asks [`admits`]. A click on a hand card, a drag, a hotkey, the controller's
//! wheel, the standing orders and a plan made before the question came all
//! end there, so none of them needs a rule of its own, and one that forgot to
//! look at the question still sends nothing.
//!
//! The question itself says what it takes
//! ([`Pending::answer_fault`]: the engine refuses by the same function). What
//! this adds is what the engine reads *before* it asks the question
//! (`Engine::apply`): a concession and the settings are taken from a seat at
//! any time, a cast is taken back only by the seat still casting, a draw is
//! offered only on one's own priority, a payment is sent only where one is
//! owed. And two things the engine does not know: that the player has put the
//! question aside and is not looking at it, and that an answer to it has left
//! already.
//!
//! Both matches are exhaustive on purpose. A new action or a new question is
//! placed here before it compiles.

use crate::i18n::Phrase;
use baylee_engine::choice::{ChoicePrompt, Pending, PlayerAction};

/// What is read before an action leaves.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts about the moment, each read by its own rule"
)]
pub struct Standing<'a> {
    /// The question standing, whoever it asks; `None` between two questions.
    pub question: Option<&'a Pending>,
    /// Whether this seat answers it, for itself or for a player it controls
    /// (CR 724.5).
    pub mine: bool,
    /// Whether this seat is casting a spell it may still take back
    /// (`PlayerView::casting`, CR 734.1).
    pub casting: bool,
    /// Whether a payment window stands open (`PlayerView::owed`, CR 605.3a).
    pub owed: bool,
    /// Whether the player has put the question aside
    /// ([`crate::browser::Browser::is_put_aside`]).
    pub put_aside: bool,
    /// Whether an answer to this very question has left already.
    pub answered: bool,
}

/// Why an action does not leave.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Held {
    /// A question of this seat's waits, and this is no answer to it.
    AnswerFirst,
    /// The question is put aside: nobody answers what they do not see.
    PutAside,
    /// The game offers no such thing now.
    NotOffered,
    /// The answer holds as many as it may.
    Full,
    /// The answer has left; the next word is the host's.
    Answered,
    /// Nobody asks this seat anything.
    NothingAsked,
}

impl Held {
    /// The one sentence a player is told, or `None` where there is nothing to
    /// tell: an answer on its way and a press between two questions are both
    /// over before a sentence could be read.
    #[must_use]
    pub const fn sentence(self) -> Option<Phrase> {
        match self {
            Self::AnswerFirst => Some(Phrase::GuardAnswerFirst),
            Self::PutAside => Some(Phrase::GuardPutAside),
            Self::NotOffered => Some(Phrase::GuardNotOffered),
            Self::Full => Some(Phrase::GuardFull),
            Self::Answered | Self::NothingAsked => None,
        }
    }
}

impl Standing<'_> {
    /// Whether a question of this seat's stands that is more than priority:
    /// one that has to be answered before anything can be played.
    #[must_use]
    pub fn asks_a_question(&self) -> bool {
        self.mine
            && self.question.is_some_and(|question| {
                self.owed || !matches!(question, Pending::Priority { .. } | Pending::GameOver(_))
            })
    }

    /// Whether a question stands that only an answer to it moves on: every
    /// one but priority, a payment window among the exceptions (it is paid
    /// with what lies on the table).
    #[must_use]
    pub fn needs_an_answer(&self) -> bool {
        self.asks_a_question() && !matches!(self.question, Some(Pending::Priority { .. }))
    }

    /// Why the turn may not be skipped on now, or `None` where it may.
    ///
    /// [`Self::at_rest`], but for a combat declaration: skipping past one is
    /// an answer to it, that nobody attacks or blocks.
    #[must_use]
    pub fn skipping(&self) -> Option<Held> {
        let combat = matches!(
            self.question,
            Some(Pending::ChooseAttackers { .. } | Pending::ChooseBlockers { .. })
        );
        self.at_rest().filter(|_| !combat)
    }

    /// Why this seat may start nothing now (play a card, pass, attack),
    /// or `None` where it may.
    ///
    /// Asked by what begins something without sending it at once: arming a
    /// card, laying a plan. [`admits`] would stop what they send; this stops
    /// them from standing there until it could be sent.
    #[must_use]
    pub fn at_rest(&self) -> Option<Held> {
        if !self.asks_a_question() {
            return None;
        }
        Some(if self.put_aside {
            Held::PutAside
        } else {
            Held::AnswerFirst
        })
    }

    /// The answer to a question of this seat's, or why it stays.
    fn answer(&self, fits: impl FnOnce(&Pending) -> bool) -> Result<(), Held> {
        let Some(question) = self.question.filter(|_| self.mine) else {
            return Err(Held::NothingAsked);
        };
        if self.answered {
            return Err(Held::Answered);
        }
        if self.put_aside {
            return Err(Held::PutAside);
        }
        if fits(question) {
            return Ok(());
        }
        Err(self.at_rest().unwrap_or(Held::NotOffered))
    }
}

/// Whether `action` may leave now, and if not, why.
///
/// # Errors
/// Why it stays: see [`Held`].
pub fn admits(standing: Standing<'_>, action: &PlayerAction) -> Result<(), Held> {
    use PlayerAction as A;
    if matches!(standing.question, Some(Pending::GameOver(_))) {
        return Err(Held::NotOffered);
    }
    match action {
        // A hold that keeps priority from being offered passes at once where
        // priority stands, and is a promise about the next one where another
        // question does. Neither may be said over a question.
        A::SetPriorityHold(hold) if hold.suppresses() => {
            standing.skipping().map_or(Ok(()), Result::Err)
        }
        // Conceding is legal for every seated player at any time
        // (CR 104.3a), and settings answer nothing: the engine takes them at
        // any time.
        A::Concede
        | A::SetPriorityHold(_)
        | A::SetAbilityYield { .. }
        | A::SetAbilityPolicy { .. } => Ok(()),
        A::CancelCast => standing.answer(|_| standing.casting),
        A::OfferDraw => standing
            .answer(|question| !standing.owed && matches!(question, Pending::Priority { .. })),
        A::PayWindow { .. } => standing
            .answer(|question| standing.owed && matches!(question, Pending::Priority { .. })),
        // One group of targets for a run of equal triggers.
        A::ChooseTargetBatch { .. } => {
            standing.answer(|question| matches!(question, Pending::ChooseTargets { .. }))
        }
        A::ChooseManaAbility { .. }
        | A::ChooseDamageSource { .. }
        | A::ChooseDamageEffect { .. }
        | A::AllocatePrevention { .. }
        | A::TakeGrantedAction { .. }
        | A::MulliganKeep
        | A::MulliganTake
        | A::PassPriority
        | A::PlayLand { .. }
        | A::CastSpell { .. }
        | A::ActivateManaAbility { .. }
        | A::ActivateAbility { .. }
        | A::DeclareAttackers { .. }
        | A::DeclareBlockers { .. }
        | A::ChooseObjects { .. }
        | A::ChooseTargets { .. }
        | A::Suspend { .. }
        | A::Foretell { .. }
        | A::Arrange { .. }
        | A::ChooseCardType(_)
        | A::ChooseColor(_)
        | A::ChooseSubtype(_)
        | A::ChooseCardName { .. }
        | A::ChooseMode(_)
        | A::ChooseNumber(_)
        | A::ChoosePlayer(_)
        | A::YesNo(_)
        | A::ChooseCounterKind(_) => {
            standing.answer(|question| question.answer_fault(action).is_none())
        }
    }
}

/// When a question of a kind is answered in the zone dialog instead of on
/// the table or on the shelf.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum InDialog {
    /// Always: the places are numbers beside the cards, and the table has
    /// nowhere to write "third".
    Always,
    /// Where a card it offers lies neither on the battlefield nor in the
    /// hand, or lies there under another.
    WhereItsCardsLie,
    /// Where it is about cards the seat is being shown and names none of
    /// them: yes or no to a card drawn, one of two piles, a number of them.
    AboutShownCards,
    /// Never: it is answered on the table, in the hand or on its own sheet.
    Never,
}

/// Which questions open the zone dialog, kind by kind.
///
/// [`crate::browser::Browser::wanted`] reads the moment by it. The tests
/// build one question of every kind from this list, so a kind that opens the
/// dialog cannot be missing from them.
#[must_use]
pub const fn in_dialog(question: &Pending) -> InDialog {
    match question {
        Pending::Arrange { .. }
        // Its receipt and its two ways out are the dialog's, even for cards
        // that lie open in the hand.
        | Pending::ChooseCards {
            prompt: ChoicePrompt::CastFaceDown { .. } | ChoicePrompt::CommandCard,
            ..
        } => InDialog::Always,
        Pending::ChooseCards { .. }
        | Pending::ChooseTargets { .. }
        | Pending::LegendChoice { .. }
        | Pending::ChooseAttackers { .. }
        | Pending::ChooseBlockers { .. } => InDialog::WhereItsCardsLie,
        Pending::ChooseManaAbility { .. }
        | Pending::ChooseDamageSource { .. }
        | Pending::ChooseDamageEffect { .. }
        | Pending::AllocatePrevention { .. }
        | Pending::Mulligan { .. }
        | Pending::MulliganBottom { .. }
        | Pending::DiscardChoice { .. }
        | Pending::ChooseSubtype { .. }
        | Pending::ChooseCardName { .. }
        | Pending::ChooseCardType { .. }
        | Pending::ChooseColor { .. }
        | Pending::YesNo { .. }
        | Pending::ChooseCastMode { .. }
        | Pending::ChooseNumber { .. }
        | Pending::ChoosePlayer { .. }
        | Pending::ChoosePile { .. }
        | Pending::ChooseCounterKind { .. } => InDialog::AboutShownCards,
        Pending::Priority { .. } | Pending::GameOver(_) => InDialog::Never,
    }
}

#[cfg(test)]
mod tests;
