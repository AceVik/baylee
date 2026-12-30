use super::card_index;

#[test]
fn gorm_the_great_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("a7195e9f-53fa-4fb5-b1f1-099c0a772090"),
        Some(baylee_core::generated::index::VIRTUS_THE_VEILED),
    );
}
