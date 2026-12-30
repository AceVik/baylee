use super::card_index;

#[test]
fn shabraz_the_skyshark_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("7599fe9a-b6a5-491b-a308-aef3bf1e9daf"),
        Some(baylee_core::generated::index::BRALLIN_SKYSHARK_RIDER),
    );
}
