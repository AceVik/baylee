use super::card_index;

#[test]
fn owen_grady_raptor_trainer_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("4eda40a2-39e5-4b0e-ba6d-8a6f89d6f55f"),
        Some(baylee_core::generated::index::BLUE_LOYAL_RAPTOR),
    );
}
