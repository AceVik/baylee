use super::card_index;

#[test]
fn trynn_champion_of_freedom_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("76771556-3eb7-4f87-aaeb-32ea81105aa2"),
        Some(baylee_core::generated::index::SILVAR_DEVOURER_OF_THE_FREE),
    );
}
