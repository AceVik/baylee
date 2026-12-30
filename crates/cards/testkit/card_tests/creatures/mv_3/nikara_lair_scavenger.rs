use super::card_index;

#[test]
fn nikara_lair_scavenger_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("2a2376b8-6962-4f9e-ba36-fd7de87dc77d"),
        Some(baylee_core::generated::index::YANNIK_SCAVENGING_SENTINEL),
    );
}
