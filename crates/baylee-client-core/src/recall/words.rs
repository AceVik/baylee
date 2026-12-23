//! The memory's words: spans, answers and reasons, the same wherever they
//! are said (the ledge, the note over it, the list, the stack panel).

use super::verdict::{Given, Why};
use super::{Aim, Answer, Entry, Span};
use crate::i18n::{Lang, Phrase};
use crate::interaction::Pick;
use baylee_core::ids::{CardIndex, ObjectId, PlayerId};

/// The names a caller knows and this crate does not: who sits where, and
/// what a card is called in the player's language.
pub trait Names {
    /// A seat's name.
    fn seat(&self, player: PlayerId) -> String;
    /// An object's name, while the view shows it.
    fn object(&self, id: ObjectId) -> Option<String>;
    /// A card's name.
    fn card(&self, card: CardIndex) -> String;
}

/// How long.
#[must_use]
pub const fn span(span: Span) -> Phrase {
    match span {
        Span::Turn => Phrase::RecallTurn,
        Span::Game => Phrase::RecallGame,
        Span::Deck => Phrase::RecallDeck,
        Span::Always => Phrase::RecallAlways,
    }
}

/// What is different this time.
#[must_use]
pub const fn why(why: Why) -> Phrase {
    match why {
        Why::Gone => Phrase::RecallGone,
        Why::Several => Phrase::RecallSeveral,
        Why::Spent => Phrase::RecallSpent,
        Why::OwnSide => Phrase::RecallOwnSide,
        Why::OtherController => Phrase::RecallOtherController,
        Why::Kills => Phrase::RecallKills,
        Why::KillsNoMore => Phrase::RecallKillsNoMore,
        Why::CostsYou => Phrase::RecallCostsYou,
        Why::Uncounted => Phrase::RecallUncounted,
        Why::Response => Phrase::RecallResponse,
        Why::Responded => Phrase::RecallResponded,
        Why::OtherChooser => Phrase::RecallOtherChooser,
        Why::Paused => Phrase::RecallPaused,
    }
}

/// An answer given to one question. `targets` says whether that question
/// asks for a target, where "no" is "no target".
#[must_use]
pub fn given(given: Given, targets: bool, lang: Lang, names: &dyn Names) -> String {
    let phrase = match given {
        Given::Yes => Phrase::RecallYes,
        Given::No if targets => Phrase::RecallNoTarget,
        Given::No => Phrase::RecallNo,
        Given::Target(Pick::Seat(player)) => return names.seat(player),
        Given::Target(Pick::Object(id)) => {
            return names
                .object(id)
                .unwrap_or_else(|| Phrase::RecallTargetGone.text(lang).to_owned());
        }
    };
    phrase.text(lang).to_owned()
}

/// What a line of the list remembers: its answer, and the pass beside it.
#[must_use]
pub fn entry(entry: &Entry, targets: bool, lang: Lang, names: &dyn Names) -> String {
    let answer = entry.answer.map(|answer| match answer {
        Answer::Yes => given(Given::Yes, targets, lang, names),
        Answer::No => given(Given::No, targets, lang, names),
        Answer::Aim(Aim::Seat(player)) => names.seat(player),
        Answer::Aim(Aim::Object(id)) => {
            given(Given::Target(Pick::Object(id)), targets, lang, names)
        }
        Answer::Aim(Aim::Myself) => Phrase::RecallMyself.text(lang).to_owned(),
        Answer::Aim(Aim::OnlyOpponent) => Phrase::RecallOpponent.text(lang).to_owned(),
        Answer::Aim(Aim::Card { card, mine }) => {
            let phrase = if mine {
                Phrase::RecallMine
            } else {
                Phrase::RecallTheirs
            };
            phrase.fill(lang, &[&names.card(card)])
        }
    });
    let pass = entry.pass.then(|| Phrase::RecallPass.text(lang).to_owned());
    answer
        .into_iter()
        .chain(pass)
        .collect::<Vec<_>>()
        .join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recall::Subject;
    use baylee_core::ids::AbilityRef;

    struct Plain;

    impl Names for Plain {
        fn seat(&self, player: PlayerId) -> String {
            format!("seat {}", player.get())
        }
        fn object(&self, _: ObjectId) -> Option<String> {
            None
        }
        fn card(&self, card: CardIndex) -> String {
            format!("card {}", card.get())
        }
    }

    #[test]
    fn a_line_says_the_answer_and_the_pass() {
        let line = |answer, pass| Entry {
            answer,
            pass,
            ..Entry::empty(
                Subject::Card(AbilityRef::new(CardIndex::new(3), 0)),
                Span::Always,
            )
        };
        let say = |e: &Entry| entry(e, true, Lang::En, &Plain);
        assert_eq!(say(&line(Some(Answer::No), true)), "No target · Pass");
        assert_eq!(say(&line(None, true)), "Pass");
        let theirs = Aim::Card {
            card: CardIndex::new(9),
            mine: false,
        };
        assert_eq!(
            say(&line(Some(Answer::Aim(theirs)), false)),
            "An opponent's card 9"
        );
        assert_eq!(
            say(&line(
                Some(Answer::Aim(Aim::Object(ObjectId::new(4, 0)))),
                false
            )),
            "Target gone",
            "an object that left names nothing any more"
        );
    }
}
