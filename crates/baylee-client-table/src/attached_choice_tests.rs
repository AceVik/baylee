//! A card question about a permanent tucked under its host (#305): a click
//! on the host answers with the one card under it the question asks for.
//! Akiri, Fearless Voyager asks for "an Equipment from a creature you
//! control", and the Equipment lies under the creature, a sliver wide or
//! folded away (15.12.2026).

use super::*;
use baylee_client_core::test_support::{ViewBuilder, printed};
use baylee_engine::choice::ChoicePrompt;

/// Grizzly Bears (2) with `under` tucked beneath it, and a question for
/// up to one of `offered`.
fn bears_carrying(under: &[(u32, &str)], offered: Vec<ObjectId>) -> Duel {
    let mut cards = vec![printed(2, 0, "Grizzly Bears", 2)];
    for (slot, name) in under {
        let mut card = printed(*slot, 0, name, 1);
        card.attached_to = Some(ObjectId::new(2, 0));
        cards.push(card);
    }
    let view = ViewBuilder::new(2).with_battlefield(0, cards).build();
    let seat = view.seat;
    let mut duel = Duel {
        interaction: Some(Interaction::new(
            Pending::ChooseCards {
                player: seat,
                options: offered,
                min: 0,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            },
            seat,
        )),
        view: Some(view),
        ..Duel::default()
    };
    rebuild_board(&mut duel);
    duel
}

fn selected(duel: &Duel) -> Vec<ObjectId> {
    duel.interaction
        .as_ref()
        .map_or_else(Vec::new, |i| i.selected().collect())
}

/// One Equipment under the Bears, and the question asks for it and not
/// for the Bears: a click on the Bears chooses the Equipment, and a second
/// takes it back.
#[test]
fn a_click_on_the_host_chooses_the_one_card_under_it_the_question_asks_for() {
    let sword = ObjectId::new(3, 0);
    let bears = ObjectId::new(2, 0);
    let mut duel = bears_carrying(&[(3, "Short Sword")], vec![sword]);
    assert_eq!(
        duel.board
            .as_ref()
            .and_then(|board| board.group(bears))
            .map(|group| group.attached.len()),
        Some(1),
        "the Short Sword is drawn under the Bears"
    );
    input::activate_card(&mut duel, bears);
    assert_eq!(selected(&duel), [sword]);
    input::activate_card(&mut duel, bears);
    assert!(selected(&duel).is_empty(), "the same click takes it back");
}

/// Two under one host are not guessed between: the click chooses nothing,
/// and the question's own list tells them apart (`Browser::wanted`).
#[test]
fn a_click_on_a_host_with_two_offered_cards_under_it_guesses_neither() {
    let sword = ObjectId::new(3, 0);
    let scimitar = ObjectId::new(4, 0);
    let mut duel = bears_carrying(
        &[(3, "Short Sword"), (4, "Leonin Scimitar")],
        vec![sword, scimitar],
    );
    input::activate_card(&mut duel, ObjectId::new(2, 0));
    assert!(selected(&duel).is_empty());
    let view = duel.view.clone().expect("a view");
    duel.browser.follow(&view, duel.interaction.as_ref());
    assert!(duel.browser.is_open(), "the list stands for the two");
}

/// A host the question asks for itself is chosen as before, whatever lies
/// under it.
#[test]
fn a_host_the_question_asks_for_is_chosen_itself() {
    let bears = ObjectId::new(2, 0);
    let sword = ObjectId::new(3, 0);
    let mut duel = bears_carrying(&[(3, "Short Sword")], vec![bears, sword]);
    input::activate_card(&mut duel, bears);
    assert_eq!(selected(&duel), [bears]);
}
