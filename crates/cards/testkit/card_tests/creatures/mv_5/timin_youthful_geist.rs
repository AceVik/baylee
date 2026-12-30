use super::card_index;

#[test]
fn timin_youthful_geist_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("0a836332-5905-4afa-a442-47d0bcf8acea"),
        Some(baylee_core::generated::index::RHODA_GEIST_AVENGER),
    );
}
