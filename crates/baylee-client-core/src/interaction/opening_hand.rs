//! Gemstone Caverns' offer from the opening hand (CR 103.6, 103.6a; report
//! 01a27940): "If this card is in your opening hand and you're not the
//! starting player, you may begin the game with Gemstone Caverns on the
//! battlefield with a luck counter on it. If you do, exile a card from your
//! hand."
//!
//! The engine asks it as a plain yes-or-no (`YesNoPrompt::Generic`) whose
//! source is the card's replacement rule, and the table drew "Yes or no?"
//! over two buttons: the owner could not tell what the game wanted. The
//! source is all the question carries, and it is enough to say the whole
//! deal — the land, its luck counter and the card it costs — on the line and
//! on both buttons. The engine's question is unchanged: a new prompt would
//! move every recorded game's hash and the frozen protocol, and the seats
//! read this same lookup (`baylee-seat`'s narrator).

use baylee_cards_dsl::{AbilityDef, ReplacementRule};
use baylee_core::ids::AbilityRef;
use baylee_engine::choice::{Pending, YesNoPrompt};

use crate::{Lang, Phrase};

/// The name of the card whose opening-hand offer `source` is — the
/// ability that begins the game with it on the battlefield with a luck
/// counter and then exiles a card from its owner's hand — in the pool's
/// English, as a named card is (`Phrase::ChosenName`). `None` for any
/// other ability.
#[must_use]
pub fn luck_offer_card(source: AbilityRef) -> Option<&'static str> {
    let def = baylee_cards::by_index(source.card)?;
    let rule = def.abilities_for_face(0).get(source.index as usize)?;
    matches!(
        rule,
        AbilityDef::Replacement(
            ReplacementRule::OpeningHandBattlefieldWithLuckCounterExilingHandCard
        )
    )
    .then(|| def.faces.first().map(|face| face.name))
    .flatten()
}

/// [`luck_offer_card`] of the question, where it is the engine's plain
/// yes-or-no about such an offer.
#[must_use]
pub fn luck_offer(pending: &Pending) -> Option<&'static str> {
    let Pending::YesNo {
        prompt: YesNoPrompt::Generic,
        source: Some(source),
        ..
    } = pending
    else {
        return None;
    };
    luck_offer_card(*source)
}

/// The question's line: what "yes" does and what it costs.
#[must_use]
pub fn luck_offer_line(card: &str, lang: Lang) -> String {
    Phrase::LuckOfferAsk.fill(lang, &[card])
}

/// The two buttons, in Yes then No order: the land onto the battlefield,
/// or kept in the hand.
#[must_use]
pub fn luck_offer_labels(pending: &Pending, lang: Lang) -> Option<[String; 2]> {
    luck_offer(pending)?;
    Some([
        Phrase::LuckOfferYes.text(lang).to_owned(),
        Phrase::LuckOfferNo.text(lang).to_owned(),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

    fn offer(source: Option<AbilityRef>) -> Pending {
        Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::Generic,
            source,
        }
    }

    /// Where the engine's own scan finds the rule: the card's ability list,
    /// by its index (`engine/mulligan.rs`, `offer_next_opening_hand_action`).
    fn gemstone() -> AbilityRef {
        let card = baylee_cards::by_oracle_id("c0adbddc-b070-4c5f-afe0-0474c72a9251").unwrap();
        let at = card
            .abilities_for_face(0)
            .iter()
            .position(|a| {
                matches!(
                    a,
                    AbilityDef::Replacement(
                        ReplacementRule::OpeningHandBattlefieldWithLuckCounterExilingHandCard
                    )
                )
            })
            .unwrap();
        AbilityRef::new(card.index, u32::try_from(at).unwrap())
    }

    #[test]
    fn gemstone_caverns_says_what_yes_does_and_what_it_costs() {
        let question = crate::Interaction::new(offer(Some(gemstone())), PlayerId::new(0));
        let line = question
            .prompt()
            .headline(Lang::De, crate::Turn::Mine, None, false);
        assert!(line.contains("Gemstone Caverns"), "{line}");
        assert!(line.contains("Glücksmarke"), "{line}");
        assert!(line.contains("Exil"), "{line}");
        let en = question
            .prompt()
            .headline(Lang::En, crate::Turn::Mine, None, false);
        assert!(en.contains("luck counter") && en.contains("exile"), "{en}");
        assert_ne!(en, Phrase::YesOrNo.text(Lang::En));
        let [yes, no] = luck_offer_labels(question.pending(), Lang::De).unwrap();
        assert_ne!(yes, Phrase::ActAnswerYes.text(Lang::De));
        assert_ne!(no, Phrase::ActAnswerNo.text(Lang::De));
        for choice in [true, false] {
            assert_eq!(
                question.answer_yes_no(choice),
                Some(baylee_engine::choice::PlayerAction::YesNo(choice))
            );
        }
    }

    #[test]
    fn any_other_plain_question_stays_yes_or_no() {
        assert_eq!(luck_offer(&offer(None)), None);
        let other = AbilityRef::new(gemstone().card, 0);
        assert_ne!(other, gemstone(), "the mana ability comes first");
        assert_eq!(luck_offer(&offer(Some(other))), None);
        let question = crate::Interaction::new(offer(None), PlayerId::new(0));
        assert_eq!(
            question
                .prompt()
                .headline(Lang::De, crate::Turn::Mine, None, false),
            Phrase::YesOrNo.text(Lang::De)
        );
    }
}
