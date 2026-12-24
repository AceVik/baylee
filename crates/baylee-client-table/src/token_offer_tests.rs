//! An offer of other tokens than those about to be created says which: the
//! shelf's line comes from the note beside the question, not from the plain
//! "you may" the engine asks.

use super::*;
use baylee_client_core::i18n::Lang;
use baylee_client_core::test_support::{ViewBuilder, statics};
use baylee_engine::choice::YesNoPrompt;
use baylee_engine::engine::{DecisionNote, NotedToken, TokenOfferOrder, TokensInsteadNote};

fn token(name: &str) -> NotedToken {
    let at = baylee_cards::tokens::ALL
        .iter()
        .position(|t| t.name == name)
        .unwrap_or_else(|| panic!("a token named {name}"));
    NotedToken::Token(u16::try_from(at).unwrap())
}

#[test]
fn the_shelf_names_the_tokens_of_an_offer() {
    let bears = baylee_cards::decks::by_name("Grizzly Bears").expect("in the pool");
    let mut view = ViewBuilder::new(2).build();
    view.awaiting = Some(view.seat);
    let mut duel = Duel {
        statics: Some(statics(0)),
        ..Duel::default()
    };
    duel.receive_view(view);
    let ask = |duel: &mut Duel, tokens_instead| {
        duel.receive_question(
            Pending::YesNo {
                player: PlayerId::new(0),
                prompt: YesNoPrompt::MayDo,
                source: None,
            },
            Some(Box::new(DecisionNote {
                tokens_instead,
                ..DecisionNote::default()
            })),
        );
    };
    let texts = crate::cardtext::CardTexts::default();
    ask(
        &mut duel,
        Some(TokensInsteadNote {
            declined: vec![(token("Soldier"), 2), (NotedToken::Card(bears, 0), 1)],
            accepted: vec![(token("Clue"), 3)],
            order: TokenOfferOrder::Only,
        }),
    );
    assert_eq!(
        duel.headline(Lang::En, &texts).unwrap(),
        "Create 3 Clue tokens instead of 2 Soldier tokens and 1 copy of Grizzly Bears?"
    );
    assert_eq!(
        duel.headline(Lang::De, &texts).unwrap(),
        "3× Hinweis statt 2× Soldat und 1 Kopie von Grizzly Bears erzeugen?"
    );

    // Any other optional ability is asked as it always was.
    ask(&mut duel, None);
    assert_eq!(
        duel.headline(Lang::En, &texts).unwrap(),
        "This ability is optional. Use it?"
    );
}
