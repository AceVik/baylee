use super::card_index;

#[test]
fn alphinaud_leveilleur_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("d16783a4-9980-451b-9af0-33866980bc8d"),
        Some(baylee_core::generated::index::ALISAIE_LEVEILLEUR),
    );
}
