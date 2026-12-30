use super::card_index;

#[test]
fn okaun_eye_of_chaos_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("7dec219b-96d1-4d4c-b3ac-15eda9d2ccc6"),
        Some(baylee_core::generated::index::ZNDRSPLT_EYE_OF_WISDOM),
    );
}
