use super::card_index;

#[test]
fn bebop_skull_crossbones_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("59a405d7-2f28-41b8-a5bb-011f45a5fdf2"),
        Some(baylee_core::generated::index::ROCKSTEADY_MUTANT_MARAUDER),
    );
}
