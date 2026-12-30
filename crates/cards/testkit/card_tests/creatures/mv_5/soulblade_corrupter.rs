use super::card_index;

#[test]
fn soulblade_corrupter_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("8d708573-10b8-44fb-b61b-9ad65e3eb465"),
        Some(baylee_core::generated::index::SOULBLADE_RENEWER),
    );
}
