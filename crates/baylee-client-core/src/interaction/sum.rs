//! A question whose answer has to reach a sum: how far the picked cards
//! bring it, in the words of the window they are picked in. How many *cards*
//! are picked says nothing there.

use baylee_engine::choice::{Measure, Pending};

use super::{Interaction, SymbolTally};
use crate::i18n::{Lang, Phrase};

/// How far the picked cards reach towards the sum the question asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SumTally {
    /// Mana symbols of one color ([`Interaction::know_the_symbols`]).
    Symbols(SymbolTally),
    /// The total power of creatures (crew, saddle, teamwork).
    Power {
        /// What the picked creatures have.
        have: i64,
        /// What the question asks for at least.
        need: i64,
    },
    /// The total mana value of cards (collect evidence, CR 701.59a).
    ManaValue {
        /// What the picked cards have.
        have: i64,
        /// What the question asks for at least.
        need: i64,
    },
}

impl SumTally {
    /// "9 of 15 black mana symbols".
    #[must_use]
    pub fn said(self, lang: Lang) -> String {
        match self {
            Self::Symbols(symbols) => symbols.said(lang),
            Self::Power { have, need } => {
                Phrase::PowerTally.fill(lang, &[&have.to_string(), &need.to_string()])
            }
            Self::ManaValue { have, need } => {
                Phrase::ManaValueTally.fill(lang, &[&have.to_string(), &need.to_string()])
            }
        }
    }

    /// "6 more symbols", or `None` once the sum is reached.
    #[must_use]
    pub fn missing(self, lang: Lang) -> Option<String> {
        let (phrase, have, need) = match self {
            Self::Symbols(symbols) => (
                Phrase::SymbolsMissing,
                i64::from(symbols.have),
                i64::from(symbols.need),
            ),
            Self::Power { have, need } | Self::ManaValue { have, need } => {
                (Phrase::TotalMissing, have, need)
            }
        };
        (have < need).then(|| phrase.fill(lang, &[&(need - have).to_string()]))
    }
}

impl Interaction {
    /// The sum the question asks for and how much of it is picked; `None` for
    /// a question that asks for none, or only for a most.
    #[must_use]
    pub fn sum_tally(&self) -> Option<SumTally> {
        if let Some(symbols) = self.symbol_tally() {
            return Some(SumTally::Symbols(symbols));
        }
        let Pending::ChooseCards {
            options,
            total: Some(total),
            ..
        } = &self.pending
        else {
            return None;
        };
        let need = i64::from(total.at_least?);
        let picked: Vec<_> = self.selected().collect();
        let have = total.sum(options, &picked);
        match total.of {
            Measure::Power => Some(SumTally::Power { have, need }),
            Measure::ManaValue => Some(SumTally::ManaValue { have, need }),
            // No question sums toughness yet.
            Measure::Toughness => None,
        }
    }
}
