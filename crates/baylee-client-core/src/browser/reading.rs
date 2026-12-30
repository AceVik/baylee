//! The order a question's cards are read in at first, per kind.
//!
//! A search is read by type, because a player looks for "a creature that
//! costs three" and not for a place in the library; a graveyard is read from
//! the card that came last, because the one just milled is the one meant;
//! cards given up for a price are read from the oldest, which is the one
//! missed least. What the player picks instead is theirs and is kept per
//! kind ([`super::habit`]).

use super::{Browser, SortKey};
use baylee_engine::choice::{ChoicePrompt, Pending};

/// How the cards of one kind of question are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// What they are sorted by.
    pub sort: SortKey,
    /// Whether that runs backwards.
    pub descending: bool,
}

impl Reading {
    const DEALT: Self = Self::by(SortKey::Place);
    const KINDS: Self = Self::by(SortKey::Type);

    const fn by(sort: SortKey) -> Self {
        Self {
            sort,
            descending: false,
        }
    }

    const fn backwards(sort: SortKey) -> Self {
        Self {
            sort,
            descending: true,
        }
    }

    /// The reading `question` opens with.
    #[must_use]
    pub const fn of(question: &Pending) -> Self {
        let Pending::ChooseCards { prompt, max, .. } = question else {
            return match question {
                Pending::Arrange { .. } => Self::DEALT,
                _ => Self::KINDS,
            };
        };
        match prompt {
            // The one that came last is the one meant.
            ChoicePrompt::FromGraveyard
            | ChoicePrompt::Dredge
            | ChoicePrompt::PlayFromExile
            | ChoicePrompt::CommandCard
            | ChoicePrompt::CastFaceDown { .. }
            // Looked-at cards lie as they were dealt.
            | ChoicePrompt::PutIntoHand
            | ChoicePrompt::PutOnBottom
            | ChoicePrompt::PutBackOnTop
            | ChoicePrompt::PutOntoBattlefield
            | ChoicePrompt::PutIntoGraveyard
            | ChoicePrompt::LookAtLibrary
            | ChoicePrompt::EntryOrder => Self::DEALT,
            // The oldest is missed least.
            ChoicePrompt::Delve | ChoicePrompt::CostExile => Self::backwards(SortKey::Place),
            ChoicePrompt::CollectEvidence { .. } => Self::backwards(SortKey::ManaValue),
            ChoicePrompt::LookAtHand if *max == 0 => Self::DEALT,
            _ => Self::KINDS,
        }
    }
}

impl Browser {
    /// Reads the cards as `question` is read, and keeps the order the player
    /// browses in for afterwards.
    pub(super) fn reads(&mut self, question: &Pending) {
        if self.browsing_order.is_none() {
            self.browsing_order = Some((self.sort, self.descending));
        }
        let Reading { sort, descending } = Reading::of(question);
        (self.sort, self.descending) = (sort, descending);
    }

    /// The question is over: its order goes with it.
    pub(super) fn reads_as_before(&mut self) {
        self.others_shown = false;
        self.every_chip = false;
        self.figures = None;
        if let Some((sort, descending)) = self.browsing_order.take() {
            (self.sort, self.descending) = (sort, descending);
        }
    }
}
