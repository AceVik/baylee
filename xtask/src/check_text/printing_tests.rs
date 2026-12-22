use super::{
    check_optional_clauses_are_offered, check_player_targets_match_the_printing,
    check_target_counts_match_the_printing,
};
use crate::PrintingTally;

fn registered(name: &str) -> &'static baylee_cards::dsl::CardDef {
    baylee_cards::decks::by_name(name)
        .and_then(baylee_cards::by_index)
        .expect("registered fixture")
}

#[test]
fn a_keyword_printed_twice_is_two_offers_of_one_target() {
    let found = |content: &str, oracle: &str| {
        let mut problems = 0;
        check_target_counts_match_the_printing(
            "fixture",
            content,
            &serde_json::json!({ "oracle_text": oracle }),
            &mut PrintingTally::default(),
            &mut problems,
        );
        problems
    };
    let offer = "Effect::MayDo { effects: &[] }], targets = Some(TargetReq::one(SPEC))\n";
    let twice = "Soulshift 4, soulshift 4 (When this creature dies, you may return up to two \
                 target Spirit cards from your graveyard to your hand.)";
    assert_eq!(found(&offer.repeat(2), twice), 0);
    assert_eq!(found(offer, twice), 1, "one instance is missing");
    let own_sentence = "You may return up to two target Spirit cards to your hand.";
    assert_eq!(found(&offer.repeat(2), own_sentence), 1);
}

#[test]
fn a_player_may_be_the_target_of_a_token_the_card_makes() {
    let found = |content: &str, maker: &str| {
        let mut problems = 0;
        check_player_targets_match_the_printing(
            "fixture",
            content,
            Some(registered(maker)),
            &serde_json::json!({
                "oracle_text": "Create a token with \"This token deals 1 damage to target player.\""
            }),
            &mut PrintingTally::default(),
            &mut problems,
        );
        problems
    };
    let made = "token: &generated_tokens::FIXTURE";
    assert_eq!(found(made, "Make Mischief"), 0);
    assert_eq!(
        found(made, "Murder Investigation"),
        1,
        "its token targets nothing"
    );
    assert_eq!(found("", "Make Mischief"), 1, "the file makes no token");
}

#[test]
fn a_draft_instruction_offers_nothing_in_the_game() {
    let found = |oracle: &str| {
        let mut problems = 0;
        check_optional_clauses_are_offered(
            "fixture",
            registered("Fog"),
            &serde_json::json!({ "oracle_text": oracle }),
            &mut PrintingTally::default(),
            &mut problems,
        );
        problems
    };
    let draft = "Draft this card face up.\nDuring the draft, you may turn this card face down.";
    assert_eq!(found(draft), 0);
    assert_eq!(found(&format!("{draft}\n{{T}}: You may draw a card.")), 1);
}
