use super::card_index;

#[test]
fn brallin_skyshark_rider_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("464df46a-079b-47c1-95e7-930160abef2f"),
        Some(baylee_core::generated::index::SHABRAZ_THE_SKYSHARK),
    );
}
