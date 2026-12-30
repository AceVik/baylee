use super::card_index;

#[test]
fn laurine_the_diversion_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("f2f8847d-17a8-4c26-8a7a-1bb6c02f2b39"),
        Some(baylee_core::generated::index::KAMBER_THE_PLUNDERER),
    );
}
