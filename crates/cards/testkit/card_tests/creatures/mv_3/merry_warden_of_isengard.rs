use super::card_index;

#[test]
fn merry_warden_of_isengard_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("1b600345-2b89-45bc-98c8-609fdd08a5fd"),
        Some(baylee_core::generated::index::PIPPIN_WARDEN_OF_ISENGARD),
    );
}
