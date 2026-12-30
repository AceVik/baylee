use super::card_index;

#[test]
fn impetuous_protege_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("a03059dd-f499-407a-9346-6710b0468202"),
        Some(baylee_core::generated::index::PROUD_MENTOR),
    );
}
