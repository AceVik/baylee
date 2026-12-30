use super::card_index;

#[test]
fn ley_weaver_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("24f1f0e9-8c9b-4f32-95ec-7af883bbeef4"),
        Some(baylee_core::generated::index::LORE_WEAVER),
    );
}
