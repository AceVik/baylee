use super::card_index;

#[test]
fn proud_mentor_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("9ad114d8-2123-4267-b30b-6f4e755bb0de"),
        Some(baylee_core::generated::index::IMPETUOUS_PROTEGE),
    );
}
