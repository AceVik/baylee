use super::card_index;

#[test]
fn toothy_imaginary_friend_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("41d6cce0-b852-4d0e-aee2-081df13dd9b8"),
        Some(baylee_core::generated::index::PIR_IMAGINATIVE_RASCAL),
    );
}
