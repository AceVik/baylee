use super::card_index;

#[test]
fn ukkima_stalking_shadow_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("b8c3cb84-0a30-420d-8fc3-bb85ce69b5e8"),
        Some(baylee_core::generated::index::CAZUR_RUTHLESS_STALKER),
    );
}
