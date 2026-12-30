use super::card_index;

#[test]
fn virtus_the_veiled_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("6da4f16c-f187-479e-b19b-78a137b1abe5"),
        Some(baylee_core::generated::index::GORM_THE_GREAT),
    );
}
