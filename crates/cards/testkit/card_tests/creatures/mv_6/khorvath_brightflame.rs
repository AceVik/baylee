use super::card_index;

#[test]
fn khorvath_brightflame_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("b96b1341-0c15-4816-be2d-5cc98b2afb63"),
        Some(baylee_core::generated::index::SYLVIA_BRIGHTSPEAR),
    );
}
