use super::card_index;

#[test]
fn rocksteady_mutant_marauder_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("506a972d-d226-44dc-95b7-a6e7a63d76cd"),
        Some(baylee_core::generated::index::BEBOP_SKULL_CROSSBONES),
    );
}
