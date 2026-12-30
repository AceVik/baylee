use super::card_index;

#[test]
fn pir_imaginative_rascal_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("7683c2b2-a06f-4691-9cc5-1968dc032885"),
        Some(baylee_core::generated::index::TOOTHY_IMAGINARY_FRIEND),
    );
}
