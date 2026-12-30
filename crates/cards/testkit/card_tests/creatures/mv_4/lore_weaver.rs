use super::card_index;

#[test]
fn lore_weaver_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("040f6f11-7fbe-4635-b935-442e41f1e704"),
        Some(baylee_core::generated::index::LEY_WEAVER),
    );
}
