use super::card_index;

#[test]
fn turtle_tracks_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("4921dac2-4adf-4ac4-b1f4-d53385afd802"),
        None,
    );
}
