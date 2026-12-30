use super::card_index;

#[test]
fn steamcore_weird_intervening_mana_spent() {
    baylee_card_testkit::card_tests::spent::check(
        card_index("e8f6caf4-4c6c-468a-9388-88c323ffe30b"),
        baylee_core::mana::ManaColor::Blue,
        baylee_core::mana::ManaColor::Red,
        4,
    );
}
