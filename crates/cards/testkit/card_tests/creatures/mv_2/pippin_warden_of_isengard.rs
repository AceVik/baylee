use super::card_index;

#[test]
fn pippin_warden_of_isengard_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("421ec8a8-2b20-4296-b8f7-010acc3f8097"),
        Some(baylee_core::generated::index::MERRY_WARDEN_OF_ISENGARD),
    );
}
