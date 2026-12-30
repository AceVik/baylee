use super::card_index;

#[test]
fn sylvia_brightspear_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("22a93a6d-fe58-4135-8ac2-6b92e9bb75a3"),
        Some(baylee_core::generated::index::KHORVATH_BRIGHTFLAME),
    );
}
