use super::card_index;

#[test]
fn lonis_genetics_expert_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::evolve(card_index(
        "52d8e492-b7b7-4ad4-8f1f-5c50993e55e0",
    ));
}
