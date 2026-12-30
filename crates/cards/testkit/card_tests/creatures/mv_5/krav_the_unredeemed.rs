use super::card_index;

#[test]
fn krav_the_unredeemed_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("316d49a0-620b-4942-a5e8-04cff15e6c01"),
        Some(baylee_core::generated::index::REGNA_THE_REDEEMER),
    );
}
