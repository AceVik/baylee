//! Read-only role counts and short, reviewable searches for the deck builder.

use super::{Coverage, DeckBuilder, Zone};
use crate::i18n::{Lang, Phrase};
use baylee_cards::deckgen::profile::{CardProfile, ROLE_CARD_DRAW};
use baylee_core::ids::CardIndex;

#[cfg(test)]
mod tests;

/// A broad role, not a legality check or a recommendation to cut a card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    /// Accelerate mana with nonlands.
    Ramp,
    /// Removal, sweepers, burn or counters.
    Answers,
    /// Draw spells and engines.
    Draw,
}

impl Goal {
    /// Display name in the statistics panel.
    #[must_use]
    pub const fn label(self) -> Phrase {
        match self {
            Self::Ramp => Phrase::AdvisorRamp,
            Self::Answers => Phrase::AdvisorAnswers,
            Self::Draw => Phrase::AdvisorDraw,
        }
    }

    const fn prompt(self) -> Phrase {
        match self {
            Self::Ramp => Phrase::AdvisorRampPrompt,
            Self::Answers => Phrase::AdvisorAnswersPrompt,
            Self::Draw => Phrase::AdvisorDrawPrompt,
        }
    }
}

/// Nonland copies in the library. One card can serve multiple roles.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Roles {
    /// All resolved nonland copies, including those without a usable profile.
    pub total: u32,
    /// Copies backed by a matching, complete local definition.
    pub checked: u32,
    ramp: u32,
    answers: u32,
    draw: u32,
}

impl Roles {
    /// Copies in each role, in stable display order.
    #[must_use]
    pub const fn rows(&self) -> [(Goal, u32); 3] {
        [
            (Goal::Ramp, self.ramp),
            (Goal::Answers, self.answers),
            (Goal::Draw, self.draw),
        ]
    }
}

impl DeckBuilder {
    /// Use the same semantic classifications as deck generation. Never guess a
    /// missing card's abilities from localized rules text or its name.
    #[must_use]
    pub fn library_roles(&self) -> Roles {
        let mut roles = Roles::default();
        for (card, copies) in self.library_rows() {
            if card.is("Land") {
                continue;
            }
            roles.total += copies;
            let Some(def) = baylee_cards::by_index(CardIndex::new(card.index)) else {
                continue;
            };
            if card.oracle_id != def.oracle_id
                || !matches!(card.coverage, Coverage::Implemented | Coverage::Generated)
                || !matches!(
                    def.coverage,
                    baylee_cards_dsl::Coverage::Implemented | baylee_cards_dsl::Coverage::Generated
                )
            {
                continue;
            }
            let profile = CardProfile::from_def(def);
            if profile.land {
                continue;
            }
            roles.checked += copies;
            if profile.is_ramp() {
                roles.ramp += copies;
            }
            if profile.is_interaction() {
                roles.answers += copies;
            }
            if profile.roles & ROLE_CARD_DRAW != 0 {
                roles.draw += copies;
            }
        }
        roles
    }

    /// Only a translated preset and a canonical colour identity enter the
    /// draft. No deck names, notes, rules text or identifiers come along.
    #[must_use]
    pub fn advisor_prompt(&self, goal: Goal, lang: Lang) -> String {
        let mut colors = [false; 5];
        let commanders = !self.commanders().is_empty();
        let mut include = |slot| {
            if let Some(card) = self.card(slot) {
                for (i, c) in "WUBRG".chars().enumerate() {
                    colors[i] |= card.identity.contains(c);
                }
            }
        };
        if commanders {
            for &slot in self.commanders() {
                include(slot);
            }
        } else {
            for row in self.entries(Zone::Main) {
                include(row.slot);
            }
        }
        let mut prompt = goal.prompt().text(lang).to_string();
        if colors.contains(&true) || commanders {
            prompt.push_str(" id<=");
            for (color, present) in "WUBRG".chars().zip(colors) {
                if present {
                    prompt.push(color);
                }
            }
            if !colors.contains(&true) {
                prompt.push('C');
            }
        }
        prompt
    }
}
