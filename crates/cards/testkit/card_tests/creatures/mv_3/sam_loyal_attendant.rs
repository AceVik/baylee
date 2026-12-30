use super::card_index;

#[test]
fn sam_loyal_attendant_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("2837be10-23ad-49d2-943e-b1e00edbbbd9"),
        Some(baylee_core::generated::index::FRODO_ADVENTUROUS_HOBBIT),
    );
}
