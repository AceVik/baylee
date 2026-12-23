//! What a chosen mode is called when no sentence of its card says it.

use baylee_core::ids::CardIndex;

use crate::i18n::{Lang, Phrase};

/// The words of mode `mode` of `card`'s face that has no sentence: the choice
/// of none of them, else its number, counted from one as the card is read.
#[must_use]
pub fn unprinted_mode(lang: Lang, card: Option<(CardIndex, usize)>, mode: usize) -> String {
    if card.is_some_and(|(card, face)| baylee_cards::lines::mode_is_none(card, face, mode)) {
        return Phrase::NoneOfTheModes.text(lang).to_string();
    }
    Phrase::CastModeNumber.fill(lang, &[&(mode + 1).to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choosing_none_is_said_and_every_other_mode_keeps_its_number() {
        let ertai = baylee_cards::decks::by_name("Ertai Resurrected").expect("in the pool");
        let said = |mode| unprinted_mode(Lang::En, Some((ertai, 0)), mode);
        assert_eq!(said(2), "None of these");
        assert_eq!(said(1), "Mode 2");
        assert_eq!(said(3), "Mode 4", "there is no such mode");
        assert_eq!(unprinted_mode(Lang::De, None, 2), "Modus 3");
    }
}
