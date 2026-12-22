use super::check_target_counts_match_the_printing;
use crate::PrintingTally;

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
