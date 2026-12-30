use super::card_index;

#[test]
fn cazur_ruthless_stalker_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("ccfc74f7-bf32-4201-ad8f-f552ed7f96f8"),
        Some(baylee_core::generated::index::UKKIMA_STALKING_SHADOW),
    );
}
