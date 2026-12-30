use super::card_index;

#[test]
fn chakram_slinger_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("5a2568fd-4c22-413e-87e2-a384002ded38"),
        Some(baylee_core::generated::index::CHAKRAM_RETRIEVER),
    );
}
