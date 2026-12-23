//! An offer of other tokens than those about to be created names both.

use super::*;
use baylee_engine::choice::{TargetPrompt, YesNoPrompt};
use baylee_engine::engine::{DecisionNote, NotedToken, TokenOfferOrder, TokensInsteadNote};

fn named(name: &str) -> NotedToken {
    let at = baylee_cards::tokens::ALL
        .iter()
        .position(|t| t.name == name)
        .unwrap_or_else(|| panic!("a token named {name}"));
    NotedToken::Token(u16::try_from(at).unwrap())
}

/// What the seat reads when `pending` comes with the offer, made by a
/// permanent on the table.
fn asked(
    pending: Pending,
    declined: Vec<(NotedToken, u32)>,
    accepted: Vec<(NotedToken, u32)>,
    order: TokenOfferOrder,
) -> String {
    let (mut view, log) = board();
    view.battlefield.push(token(90, 0, "Flitwing", 2, 2));
    let mut request = request(view, pending, log);
    request.note = Some(Box::new(DecisionNote {
        source: Some(id(90)),
        tokens_instead: Some(TokensInsteadNote {
            declined,
            accepted,
            order,
        }),
        ..DecisionNote::default()
    }));
    Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text
}

#[test]
fn a_yes_or_no_says_what_each_answer_creates() {
    let text = asked(
        Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::MayDo,
            source: None,
        },
        vec![(named("Soldier"), 2), (named("Squirrel"), 2)],
        vec![(named("Clue"), 2), (named("Squirrel"), 2)],
        TokenOfferOrder::Before,
    );
    for line in [
        "QUESTION: Flitwing #90 offers: Create 2 Clue tokens and 2 Squirrel tokens instead of \
         2 Soldier tokens and 2 Squirrel tokens? (If you decline, you are asked again after \
         the other replacements.)",
        "Yes: create 2 Clue tokens and 2 Squirrel tokens",
        "No: create 2 Soldier tokens and 2 Squirrel tokens",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
}

/// The choice of the permanent to copy is asked as a clone's is, and nothing
/// enters as a copy here.
#[test]
fn a_permanent_to_copy_is_chosen_for_the_tokens() {
    let text = asked(
        Pending::ChooseTargets {
            player: PlayerId::new(0),
            options: vec![id(90)],
            player_options: Vec::new(),
            min: 0,
            max: 1,
            reason: TargetPrompt::CopyOf,
        },
        vec![(named("Soldier"), 2)],
        vec![(NotedToken::Chosen, 2)],
        TokenOfferOrder::Only,
    );
    assert!(
        text.contains(
            "QUESTION: Flitwing #90 offers: Choose a permanent to create 2 copies of it \
             instead of 2 Soldier tokens, or choose none."
        ),
        "{text}"
    );
    assert!(!text.contains("enters as a copy"), "{text}");
}
