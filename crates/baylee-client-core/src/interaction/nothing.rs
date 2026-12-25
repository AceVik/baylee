//! Taking none of the cards a question offers.
//!
//! "You may discard a card", "you may put a land card from your hand onto the
//! battlefield": the empty answer is a legal one, and it was the answer the
//! confirm key gave as long as no card was picked. That key also passes
//! priority, so it is on its way down when such a question arrives, and the
//! choice was over before its player had read it. Nothing taken is therefore
//! an answer with a name, a button and a key ("no") of its own, and the
//! confirm key waits for a card (`crate::ledge`, `docs/client.md`).

use super::Interaction;
use crate::i18n::Phrase;
use baylee_engine::choice::{ChoicePrompt, Pending};

impl Interaction {
    /// What the answer "none of them" is called, where the question offers
    /// cards and none of them has to be taken.
    ///
    /// `None` where some have to be, also by a sum they must reach (evidence
    /// that is collected), where there is nothing to take, and where the
    /// question is somebody else's.
    #[must_use]
    pub fn nothing_answer(&self) -> Option<Phrase> {
        let Pending::ChooseCards {
            options,
            min: 0,
            max: 1..,
            prompt,
            ..
        } = self.pending()
        else {
            return None;
        };
        if options.is_empty() || !self.is_mine() || !self.nothing_adds_up() {
            return None;
        }
        Some(match prompt {
            ChoicePrompt::RevealOrEnterTapped => Phrase::RevealNothing,
            ChoicePrompt::CastFaceDown { .. } => Phrase::DeclineCast,
            _ => Phrase::BrowseNone,
        })
    }

    /// Whether the empty answer keeps the sum the question asks for. Evidence
    /// is asked for with no least number of cards, and none of them is still
    /// no answer: the engine refuses it, and a button that sent it did
    /// nothing.
    #[must_use]
    pub fn nothing_adds_up(&self) -> bool {
        let Pending::ChooseCards {
            options,
            total: Some(total),
            ..
        } = self.pending()
        else {
            return true;
        };
        total.fault(options, &[]).is_none()
    }

    /// Whether such a question stands and no card is picked: the state in
    /// which confirming would decline it unseen.
    #[must_use]
    pub fn nothing_picked_yet(&self) -> bool {
        self.pick_count() == 0 && self.nothing_answer().is_some()
    }
}
