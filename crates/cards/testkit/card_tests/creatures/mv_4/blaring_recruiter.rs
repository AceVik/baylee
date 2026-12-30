use super::card_index;

#[test]
fn blaring_recruiter_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("33e9db5a-986d-4731-88c9-87de6f967db4"),
        Some(baylee_core::generated::index::BLARING_CAPTAIN),
    );
}
