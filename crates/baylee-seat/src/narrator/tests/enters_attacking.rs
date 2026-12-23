//! What a creature that enters attacking attacks (CR 508.4).

use super::*;
use baylee_core::types::TypeSet;
use baylee_engine::choice::ChoicePrompt;

#[test]
fn a_creature_that_enters_attacking_is_asked_about_in_words() {
    let (mut view, _) = board();
    let mut walker = token(47, 1, "Walker", 0, 0);
    walker.types = TypeSet::PLANESWALKER;
    view.battlefield.push(walker);
    let ask = || Pending::ChooseCards {
        player: ME,
        options: vec![id(47)],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    };
    let words = "none to attack the player";
    assert!(!question_of(view.clone(), ask()).contains(words));
    view.phase = baylee_view::Phase::Combat;
    let question = question_of(view, ask());
    assert!(question.contains(words), "{question}");
}
