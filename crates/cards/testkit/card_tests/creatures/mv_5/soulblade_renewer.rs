use super::card_index;

#[test]
fn soulblade_renewer_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("7ccc2740-e659-452d-95e8-5dee958322fa"),
        Some(baylee_core::generated::index::SOULBLADE_CORRUPTER),
    );
}
