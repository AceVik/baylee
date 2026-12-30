use super::card_index;

#[test]
fn frodo_adventurous_hobbit_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("58ee8c10-7be8-4889-944d-13cae0a4166d"),
        Some(baylee_core::generated::index::SAM_LOYAL_ATTENDANT),
    );
}
