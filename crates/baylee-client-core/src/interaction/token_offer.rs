//! "If you would create one or more tokens, you may create that many Clue
//! tokens instead": the engine asks a plain "you may", or which permanent to
//! copy, and the note beside the question says what a no and a yes come to
//! (`TokensInsteadNote`). The line then names the tokens of both, because an
//! optional ability one may "use" says neither.
//!
//! The language-model seat reads the same words in English.

use baylee_engine::choice::{Pending, TargetPrompt, YesNoPrompt};
use baylee_engine::engine::{NotedToken, TokenOfferOrder, TokensInsteadNote};

use super::Interaction;
use crate::{Lang, Phrase};

/// How many kinds of token one side of the client's line names. A note lists
/// up to sixteen, those the offer is about first.
const NAMED_KINDS: usize = 3;

/// An offer of other tokens in words: what is created after a yes and after
/// a no. `named` calls a registry token and a card by name; what it has no
/// name for, and every kind past the first `most`, is counted together at
/// the end. `None` for a note that lists nothing on one side.
#[must_use]
pub fn token_offer_words(
    offer: &TokensInsteadNote,
    lang: Lang,
    most: usize,
    named: &dyn Fn(NotedToken) -> Option<String>,
) -> Option<(String, String)> {
    let listed = |kinds: &[(NotedToken, u32)]| {
        let mut parts: Vec<String> = Vec::new();
        let mut rest = 0u32;
        for &(kind, count) in kinds {
            let words = if parts.len() < most {
                one_kind(lang, kind, count, named)
            } else {
                None
            };
            match words {
                Some(words) => parts.push(words),
                None => rest = rest.saturating_add(count),
            }
        }
        if rest > 0 {
            parts.push(Phrase::TokenOfferOthers.fill_count(lang, wide(rest), &[]));
        }
        let last = parts.pop()?;
        let head = parts
            .into_iter()
            .reduce(|list, next| Phrase::OptionTogether.fill(lang, &[&list, &next]));
        Some(match head {
            Some(head) => Phrase::LogAnd.fill(lang, &[&head, &last]),
            None => last,
        })
    };
    Some((listed(&offer.accepted)?, listed(&offer.declined)?))
}

fn wide(count: u32) -> usize {
    usize::try_from(count).unwrap_or(usize::MAX)
}

/// One kind with its count, where it has a name.
fn one_kind(
    lang: Lang,
    kind: NotedToken,
    count: u32,
    named: &dyn Fn(NotedToken) -> Option<String>,
) -> Option<String> {
    let count = wide(count);
    Some(match kind {
        NotedToken::Token(_) => Phrase::TokenOfferKind.fill_count(lang, count, &[&named(kind)?]),
        NotedToken::Card(..) => Phrase::TokenOfferCard.fill_count(lang, count, &[&named(kind)?]),
        NotedToken::Chosen => Phrase::TokenOfferChosen.fill_count(lang, count, &[]),
        NotedToken::Unnamed => return None,
    })
}

/// The offer as one question: a yes or no, or the choice of the permanent the
/// tokens become copies of. `None` for any other question.
#[must_use]
pub fn token_offer_line(
    pending: &Pending,
    offer: &TokensInsteadNote,
    lang: Lang,
    most: usize,
    named: &dyn Fn(NotedToken) -> Option<String>,
) -> Option<String> {
    let phrase = match pending {
        Pending::YesNo {
            prompt: YesNoPrompt::MayDo,
            ..
        } => Phrase::TokenOffer,
        Pending::ChooseTargets {
            reason: TargetPrompt::CopyOf,
            ..
        } => Phrase::TokenOfferCopy,
        _ => return None,
    };
    let (accepted, declined) = token_offer_words(offer, lang, most, named)?;
    let question = phrase.fill(lang, &[&accepted, &declined]);
    Some(match offer.order {
        // Declined, it comes once more behind the others, for other counts.
        TokenOfferOrder::Before => Phrase::TokenOfferAgain.fill(lang, &[&question]),
        TokenOfferOrder::Only | TokenOfferOrder::After => question,
    })
}

impl Interaction {
    /// The line of an offer of other tokens than those about to be created
    /// ([`token_offer_line`]), where this question is one.
    #[must_use]
    pub fn token_offer(
        &self,
        lang: Lang,
        named: &dyn Fn(NotedToken) -> Option<String>,
    ) -> Option<String> {
        if !self.is_mine() {
            return None;
        }
        let offer = self.note()?.tokens_instead.as_ref()?;
        token_offer_line(self.pending(), offer, lang, NAMED_KINDS, named)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::{CardIndex, ObjectId, PlayerId};
    use baylee_engine::engine::DecisionNote;

    const SOLDIER: NotedToken = NotedToken::Token(1);
    const CLUE: NotedToken = NotedToken::Token(2);
    const SQUIRREL: NotedToken = NotedToken::Token(3);
    const BEARS: NotedToken = NotedToken::Card(CardIndex::new(9), 0);

    fn may() -> Pending {
        Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::MayDo,
            source: None,
        }
    }

    fn copying() -> Pending {
        Pending::ChooseTargets {
            player: PlayerId::new(0),
            options: vec![ObjectId::new(4, 0)],
            player_options: Vec::new(),
            min: 0,
            max: 1,
            reason: TargetPrompt::CopyOf,
        }
    }

    fn line(
        pending: Pending,
        lang: Lang,
        declined: &[(NotedToken, u32)],
        accepted: &[(NotedToken, u32)],
        order: TokenOfferOrder,
    ) -> Option<String> {
        let note = DecisionNote {
            tokens_instead: Some(TokensInsteadNote {
                declined: declined.to_vec(),
                accepted: accepted.to_vec(),
                order,
            }),
            ..DecisionNote::default()
        };
        let named = |kind| {
            let english = match kind {
                SOLDIER => "Soldier",
                CLUE => "Clue",
                SQUIRREL => "Squirrel",
                BEARS => return Some("Grizzly Bears".to_string()),
                _ => return None,
            };
            Some(crate::type_names::token_name(english, lang))
        };
        Interaction::new(pending, PlayerId::new(0))
            .about(Some(Box::new(note)))
            .token_offer(lang, &named)
    }

    /// Raise the Alarm with Flitwing and Chatterfang: both whole results.
    #[test]
    fn an_offer_names_the_tokens_of_a_yes_and_of_a_no_in_every_language() {
        let said = |lang| {
            line(
                may(),
                lang,
                &[(SOLDIER, 2), (SQUIRREL, 2)],
                &[(CLUE, 2), (SQUIRREL, 2)],
                TokenOfferOrder::Only,
            )
            .expect("an offer")
        };
        assert_eq!(
            said(Lang::En),
            "Create 2 Clue tokens and 2 Squirrel tokens instead of 2 Soldier tokens and \
             2 Squirrel tokens?"
        );
        assert_eq!(
            said(Lang::De),
            "2× Hinweis und 2× Eichhörnchen statt 2× Soldat und 2× Eichhörnchen erzeugen?"
        );
        for lang in Lang::SUPPORTED {
            let words = said(lang);
            assert_eq!(words.matches('2').count(), 4, "{lang:?}: {words}");
            for english in ["Clue", "Soldier", "Squirrel"] {
                let name = crate::type_names::token_name(english, lang);
                assert!(words.contains(&name), "{lang:?}: {words}");
            }
        }
    }

    #[test]
    fn a_no_that_is_asked_again_says_so() {
        let said =
            |order| line(may(), Lang::En, &[(SOLDIER, 1)], &[(CLUE, 1)], order).expect("an offer");
        let once = "Create 1 Clue token instead of 1 Soldier token?";
        assert_eq!(said(TokenOfferOrder::Only), once);
        assert_eq!(said(TokenOfferOrder::After), once);
        assert_eq!(
            said(TokenOfferOrder::Before),
            format!("{once} (If you decline, you are asked again after the other replacements.)")
        );
    }

    #[test]
    fn copies_are_of_the_permanent_to_choose_or_of_a_card() {
        assert_eq!(
            line(
                copying(),
                Lang::En,
                &[(BEARS, 2)],
                &[(NotedToken::Chosen, 2), (SQUIRREL, 1)],
                TokenOfferOrder::Only,
            )
            .as_deref(),
            Some(
                "Choose a permanent to create 2 copies of it and 1 Squirrel token instead of \
                 2 copies of Grizzly Bears, or choose none."
            )
        );
    }

    /// What has no name is counted, alone or behind the others, and a long
    /// list ends in a count instead of filling the table's edge.
    #[test]
    fn what_is_not_named_is_counted_at_the_end() {
        let said = |declined: &[_], accepted: &[_]| {
            line(may(), Lang::En, declined, accepted, TokenOfferOrder::Only)
        };
        assert_eq!(
            said(&[(NotedToken::Unnamed, 1)], &[(CLUE, 1)]).as_deref(),
            Some("Create 1 Clue token instead of 1 other token?")
        );
        assert_eq!(
            said(
                &[(SOLDIER, 2)],
                &[
                    (CLUE, 1),
                    (SOLDIER, 2),
                    (SQUIRREL, 3),
                    (BEARS, 4),
                    (NotedToken::Unnamed, 5)
                ]
            )
            .as_deref(),
            Some(
                "Create 1 Clue token, 2 Soldier tokens, 3 Squirrel tokens and 9 other tokens \
                 instead of 2 Soldier tokens?"
            )
        );
        // A name the caller lacks counts too; a side with nothing on it is no
        // offer to word.
        assert_eq!(
            said(&[(NotedToken::Token(99), 2)], &[(CLUE, 2)]).as_deref(),
            Some("Create 2 Clue tokens instead of 2 other tokens?")
        );
        assert_eq!(said(&[], &[(CLUE, 2)]), None);
    }

    #[test]
    fn only_this_seats_own_offer_is_worded() {
        let offer = TokensInsteadNote {
            declined: vec![(SOLDIER, 2)],
            accepted: vec![(CLUE, 2)],
            order: TokenOfferOrder::Only,
        };
        let note = DecisionNote {
            tokens_instead: Some(offer),
            ..DecisionNote::default()
        };
        let asked = |pending, seat| {
            Interaction::new(pending, PlayerId::new(seat))
                .about(Some(Box::new(note.clone())))
                .token_offer(Lang::En, &|_| Some("Clue".into()))
        };
        assert!(asked(may(), 0).is_some());
        assert_eq!(asked(may(), 1), None);
        let kicker = Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::Kicker,
            source: None,
        };
        assert_eq!(asked(kicker, 0), None);
    }
}
