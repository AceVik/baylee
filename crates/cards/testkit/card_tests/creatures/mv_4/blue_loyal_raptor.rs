use super::card_index;

#[test]
fn blue_loyal_raptor_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("4f13ed2e-7790-499f-87bf-07480b567811"),
        Some(baylee_core::generated::index::OWEN_GRADY_RAPTOR_TRAINER),
    );
}
