use super::card_index;

#[test]
fn silvar_devourer_of_the_free_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("09199ebd-2c09-455f-ac10-3dbff8e6d428"),
        Some(baylee_core::generated::index::TRYNN_CHAMPION_OF_FREEDOM),
    );
}
