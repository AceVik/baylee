use super::card_index;

#[test]
fn kamber_the_plunderer_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("0b620775-70a5-4423-8453-e403a5b79554"),
        Some(baylee_core::generated::index::LAURINE_THE_DIVERSION),
    );
}
