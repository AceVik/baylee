use super::card_index;

#[test]
fn chakram_retriever_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("8ad2ecd5-2d50-4a54-a672-335d7e636a5a"),
        Some(baylee_core::generated::index::CHAKRAM_SLINGER),
    );
}
