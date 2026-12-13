//! Read-only role counts and short, reviewable searches for the deck builder.

use super::statistics::LibraryStatistics;
use super::{Coverage, DeckBuilder, PoolCard, Zone};
use crate::i18n::{Lang, Phrase};
use baylee_cards::deckgen::profile::{CardProfile, ROLE_CARD_DRAW};
use baylee_core::ids::CardIndex;

mod examples;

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
    /// Lands for the first two land drops.
    Land,
    /// Nonlands with mana value at most two.
    Early,
}

impl Goal {
    /// Display name in the statistics panel.
    #[must_use]
    pub const fn label(self) -> Phrase {
        match self {
            Self::Ramp => Phrase::AdvisorRamp,
            Self::Answers => Phrase::AdvisorAnswers,
            Self::Draw => Phrase::AdvisorDraw,
            Self::Land => Phrase::GroupLands,
            Self::Early => Phrase::AdvisorEarly,
        }
    }

    const fn prompt(self) -> Phrase {
        match self {
            Self::Ramp => Phrase::AdvisorRampPrompt,
            Self::Answers => Phrase::AdvisorAnswersPrompt,
            Self::Draw => Phrase::AdvisorDrawPrompt,
            Self::Land => Phrase::AdvisorLandPrompt,
            Self::Early => Phrase::AdvisorEarlyPrompt,
        }
    }
}

/// One local what-if, with library size held fixed. No card is edited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swap {
    /// Group to look for.
    pub goal: Goal,
    /// How many cards outside this group would be replaced.
    pub extra: u32,
    /// Target number of hits in the opening seven, before any mulligans.
    pub minimum: u32,
    /// Current probability of reaching the target.
    pub before: f64,
    /// Probability if the hypothetical swaps were made.
    pub after: f64,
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

    /// Prioritise the first two lands and an early spell when the player
    /// is more likely to miss than hit. Otherwise compare the least common
    /// role, omitting ramp when most spells already cost two or less.
    /// Incomplete role coverage must never be treated as a missing role.
    #[must_use]
    pub fn swap(&self, library: LibraryStatistics) -> Option<Swap> {
        if library.cards > super::MAX_DECK_CARDS
            || library.early > library.cards.checked_sub(library.lands)?
        {
            return None;
        }
        let [two_lands, _, early] = library.opening_odds()?;
        let (goal, count, minimum): (Goal, u32, u32) = if two_lands < 0.5 {
            (Goal::Land, library.lands, 2)
        } else if early < 0.5 {
            (Goal::Early, library.early, 1)
        } else {
            if self.total != self.checked || self.total != library.cards - library.lands {
                return None;
            }
            let (goal, count) = [
                (Goal::Answers, self.answers),
                (Goal::Draw, self.draw),
                (Goal::Ramp, self.ramp),
            ]
            .into_iter()
            .filter(|(role, _)| *role != Goal::Ramp || library.early * 2 < self.total)
            .min_by_key(|(_, count)| *count)?;
            (goal, count, 1)
        };
        let extra = minimum.saturating_sub(count).max(1);
        let before = library.hits_at_least(count, 7, minimum)?;
        let after = library.hits_at_least(count.checked_add(extra)?, 7, minimum)?;
        // Avoid a suggestion when its visible percentage cannot change.
        ((after * 1000.0).round() > (before * 1000.0).round()).then_some(Swap {
            goal,
            extra,
            minimum,
            before,
            after,
        })
    }
}

pub(super) fn definition(card: &PoolCard) -> Option<&'static baylee_cards_dsl::CardDef> {
    let def = baylee_cards::by_index(CardIndex::new(card.index))?;
    (card.oracle_id == def.oracle_id
        && matches!(card.coverage, Coverage::Implemented | Coverage::Generated)
        && matches!(
            def.coverage,
            baylee_cards_dsl::Coverage::Implemented | baylee_cards_dsl::Coverage::Generated
        ))
    .then_some(def)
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
            let Some(def) = definition(card) else {
                continue;
            };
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

    fn advisor_colours(&self) -> Option<[bool; 5]> {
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
        (colors.contains(&true) || commanders).then_some(colors)
    }

    /// Only the translated preset, playable coverage, canonical colours and
    /// supported format keys enter the draft. No deck or list names, notes,
    /// rules text or identifiers come along.
    #[must_use]
    pub fn advisor_prompt(&self, goal: Goal, lang: Lang) -> String {
        let mut prompt = goal.prompt().text(lang).to_string();
        prompt.push_str(" is:playable");
        if let Some(colors) = self.advisor_colours() {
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
        // The assistant knows a smaller set of formats than the catalog.
        // A custom ban list can deliberately lift an official ban.
        let format = self.format();
        if self.list().is_none()
            && matches!(
                format,
                "standard" | "pioneer" | "modern" | "legacy" | "vintage" | "pauper" | "commander"
            )
            && self
                .pool_facts()
                .is_some_and(|facts| facts.knows_format(format))
        {
            prompt.push_str(" f:");
            prompt.push_str(format);
        }
        prompt
    }
}
