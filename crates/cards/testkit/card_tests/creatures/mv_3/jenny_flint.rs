use super::card_index;

#[test]
fn jenny_flint_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("d57adf99-972a-43fe-9ba2-2b01e673252f"),
        Some(baylee_core::generated::index::MADAME_VASTRA),
    );
}
