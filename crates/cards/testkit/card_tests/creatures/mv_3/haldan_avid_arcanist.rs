use super::card_index;

#[test]
fn haldan_avid_arcanist_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("6a0b78fb-3838-47d9-8d1a-b6b0c0e8927d"),
        Some(baylee_core::generated::index::PAKO_ARCANE_RETRIEVER),
    );
}
