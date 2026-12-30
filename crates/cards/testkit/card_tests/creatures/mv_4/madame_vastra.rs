use super::card_index;

#[test]
fn madame_vastra_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("4789357c-3ab7-4327-b5ee-b1110ddb876f"),
        Some(baylee_core::generated::index::JENNY_FLINT),
    );
}
