use super::card_index;

#[test]
fn alisaie_leveilleur_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("4bd1d079-314e-4fb5-9b43-c9c83e5528bc"),
        Some(baylee_core::generated::index::ALPHINAUD_LEVEILLEUR),
    );
}
