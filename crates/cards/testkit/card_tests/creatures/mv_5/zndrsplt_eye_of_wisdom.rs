use super::card_index;

#[test]
fn zndrsplt_eye_of_wisdom_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("502849a6-8e65-40f3-b348-a41c4f939768"),
        Some(baylee_core::generated::index::OKAUN_EYE_OF_CHAOS),
    );
}
