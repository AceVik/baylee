//! Two piles that one player makes and another chooses from (CR 700.3).
//!
//! The engine asks "which cards are the first pile" and "which pile", and
//! says neither what becomes of the pile chosen nor that one of them lies
//! face down. Both are in the definition of what resolves: Fact or Fiction
//! puts the pile into a hand, Do or Die destroys it, and Riddles in the Dark
//! lets an opponent choose for the player who gets the cards, between a pile
//! everybody sees and one nobody does.

use baylee_cards_dsl::{Amount, ChooseMove, ChooseZone, Effect};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::Pending;
use baylee_view::PlayerView;

use crate::choicewords::topmost_instructions;

/// What becomes of the pile chosen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PileUse {
    /// It goes to a hand, and the other pile to the same player's graveyard.
    Hand {
        /// Whose, where the player who chooses is another.
        of: Option<PlayerId>,
    },
    /// Its permanents are destroyed.
    Destroyed,
    /// Its permanents are sacrificed.
    Sacrificed,
    /// It is exiled, and the other pile goes onto the battlefield.
    Exiled,
    /// Something this reading has no words for.
    Other,
}

/// The two piles of what resolves, as its definition has them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Separation {
    /// The first pile lies face down for everybody but who made it.
    face_down: bool,
    chosen: Fate,
    unchosen: Fate,
}

/// What instructions about one pile do with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fate {
    Moved(ChooseMove),
    Destroyed,
    Sacrificed,
    /// Nothing, several things, or one this reading does not know.
    Unread,
}

/// What becomes of the pile `pending` asks for. `None` for every other
/// question, for the label of a Raging River, which is a pile of blockers,
/// and where nothing on the stack says what the piles are.
#[must_use]
pub fn pile_use(pending: &Pending, view: &PlayerView) -> Option<PileUse> {
    let Pending::ChoosePile {
        player,
        piles,
        label: None,
    } = pending
    else {
        return None;
    };
    let separation = separation(view)?;
    Some(match (separation.chosen, separation.unchosen) {
        (Fate::Moved(ChooseMove::Hand), Fate::Moved(ChooseMove::Graveyard)) => {
            let cards: Vec<_> = piles.iter().flatten().copied().collect();
            // Cards nobody may see are the controller's: every such card
            // speaks of "your library".
            let owner = crate::decision::cards_owner(view, &cards)
                .or_else(|| view.stack.last().map(|row| row.controller));
            PileUse::Hand {
                of: owner.filter(|owner| owner != player),
            }
        }
        (Fate::Destroyed, _) => PileUse::Destroyed,
        (Fate::Sacrificed, _) => PileUse::Sacrificed,
        (Fate::Moved(ChooseMove::Exile), Fate::Moved(ChooseMove::Battlefield { .. })) => {
            PileUse::Exiled
        }
        _ => PileUse::Other,
    })
}

/// Whether the first of the two piles lies face down beside one that everybody
/// sees, for the player who makes them and for the one who chooses. Asked of
/// a question about two piles.
#[must_use]
pub fn first_pile_lies_face_down(view: &PlayerView) -> bool {
    separation(view).is_some_and(|separation| separation.face_down)
}

fn separation(view: &PlayerView) -> Option<Separation> {
    topmost_instructions(view)
        .into_iter()
        .find_map(separated_by)
}

fn separated_by(effect: &'static Effect) -> Option<Separation> {
    match effect {
        Effect::RevealAndSeparate { .. } => Some(Separation {
            face_down: false,
            chosen: Fate::Moved(ChooseMove::Hand),
            unchosen: Fate::Moved(ChooseMove::Graveyard),
        }),
        Effect::SeparateIntoTwoPiles {
            chosen_pile,
            unchosen_pile,
            ..
        }
        | Effect::SeparateFaceDownAndFaceUp {
            chosen_pile,
            unchosen_pile,
            ..
        } => Some(Separation {
            face_down: matches!(effect, Effect::SeparateFaceDownAndFaceUp { .. }),
            chosen: fate(chosen_pile),
            unchosen: fate(unchosen_pile),
        }),
        _ => None,
    }
}

fn fate(effects: &'static [Effect]) -> Fate {
    let mut fates = Vec::new();
    Effect::walk(effects, &mut 0, &mut |effect| match effect {
        // "Put that pile …": of the cards found none is chosen, and those
        // not chosen go there.
        Effect::ChooseCardEx {
            zone: ChooseZone::Found,
            max: Amount::Fixed(0),
            movement: ChooseMove::None,
            not_chosen_movement,
            ..
        } => fates.push(Fate::Moved(*not_chosen_movement)),
        Effect::Destroy { .. } => fates.push(Fate::Destroyed),
        Effect::SacrificeEvent => fates.push(Fate::Sacrificed),
        // Carries out what it holds, once for each object of the pile.
        Effect::RepeatEachObject { .. } => {}
        _ => fates.push(Fate::Unread),
    });
    match fates.as_slice() {
        [only] => *only,
        _ => Fate::Unread,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choicewords::pool::pile_questions;
    use crate::i18n::Phrase;
    use crate::{Interaction, Lang, Turn};
    use baylee_cards_dsl::{Filter, PlayerRel};

    fn line(pending: &Pending, view: &PlayerView) -> String {
        Interaction::new(pending.clone(), view.seat)
            .prompt_in(view)
            .headline(Lang::En, Turn::Mine, None, false)
    }

    /// "Choose a pile for your hand" was said of every pile, also of the one
    /// that Do or Die destroys. Two cards do with a pile what no words are
    /// written for; a third one has to be looked at.
    #[test]
    fn every_pile_of_the_pool_says_what_becomes_of_it() {
        let questions = pile_questions();
        let mut other = Vec::new();
        for [made, chosen] in &questions {
            let name = chosen.name;
            let used = pile_use(&chosen.pending, &chosen.view);
            assert_eq!(pile_use(&made.pending, &made.view), None, "{name}");
            let said = line(&chosen.pending, &chosen.view);
            let hand = said == Phrase::ChoosePileForHand.text(Lang::En);
            assert_eq!(
                hand,
                used == Some(PileUse::Hand { of: None }),
                "{name}: {said}"
            );
            assert_ne!(used, None, "{name}");
            if used == Some(PileUse::Other) {
                other.push(name);
            }
            let face_down = line(&made.pending, &made.view).contains("face-down");
            assert_eq!(face_down, first_pile_lies_face_down(&made.view), "{name}");
        }
        other.sort_unstable();
        assert_eq!(other, ["Brilliant Ultimatum", "Truth or Tale"]);
        assert!(questions.len() >= 11, "only {} cards", questions.len());
    }

    fn of_card(name: &str) -> (Pending, PlayerView) {
        let [_, chosen] = pile_questions()
            .into_iter()
            .find(|[_, chosen]| chosen.name == name)
            .expect("a pool card with two piles");
        (chosen.pending, chosen.view)
    }

    #[test]
    fn a_pile_that_is_lost_is_called_so() {
        for (name, words) in [
            ("Do or Die", Phrase::ChoosePileDestroyed),
            ("Liliana of the Veil", Phrase::ChoosePileSacrificed),
            ("Death or Glory", Phrase::ChoosePileExiled),
            ("Fact or Fiction", Phrase::ChoosePileForHand),
        ] {
            let (pending, view) = of_card(name);
            assert_eq!(line(&pending, &view), words.text(Lang::En), "{name}");
        }
    }

    /// Steam Augury is cast by one player and the pile chosen by another: the
    /// cards go to the hand of the one who cast it, whether the table sees
    /// one of them or none. "Your hand" had the opponent pick the better pile.
    #[test]
    fn an_opponent_chooses_for_the_hand_of_another() {
        let caster = PlayerId::new(1);
        for name in [
            "Steam Augury",
            "Riddles in the Dark",
            "Curator of Destinies",
        ] {
            let (pending, mut view) = of_card(name);
            for object in view.battlefield.iter_mut().chain(&mut view.stack) {
                object.owner = caster;
                object.controller = caster;
            }
            let theirs = Some(PileUse::Hand { of: Some(caster) });
            assert_eq!(pile_use(&pending, &view), theirs, "{name}");
            let said = line(&pending, &view);
            assert!(
                said.ends_with("the other goes to their graveyard"),
                "{said}"
            );
            assert!(!said.contains("your"), "{said}");
            view.battlefield.clear();
            assert_eq!(pile_use(&pending, &view), theirs, "{name}");
            view.stack.clear();
            assert_eq!(pile_use(&pending, &view), None, "{name}");
        }
    }

    const fn put(to: ChooseMove) -> Effect {
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Found,
            filter: &Filter::Any,
            min: 0,
            max: Amount::Fixed(0),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: to,
            then: &[],
            for_unchosen: &[],
        }
    }

    #[test]
    fn a_face_down_pile_is_read_from_its_own_instruction() {
        static RIDDLE: Effect = Effect::SeparateFaceDownAndFaceUp {
            separator: PlayerRel::You,
            pile_chooser: PlayerRel::Opponent,
            library: PlayerRel::You,
            count: Amount::Fixed(4),
            chosen_pile: &[put(ChooseMove::Hand)],
            unchosen_pile: &[put(ChooseMove::Graveyard)],
        };
        static TWICE: &[Effect] = &[put(ChooseMove::Hand), Effect::SacrificeEvent];
        let read = separated_by(&RIDDLE).expect("two piles");
        assert!(read.face_down);
        assert_eq!(read.chosen, Fate::Moved(ChooseMove::Hand));
        assert_eq!(read.unchosen, Fate::Moved(ChooseMove::Graveyard));
        // Several things done with a pile are no single one of them.
        assert_eq!(fate(TWICE), Fate::Unread);
        assert_eq!(fate(&[]), Fate::Unread);
    }
}
