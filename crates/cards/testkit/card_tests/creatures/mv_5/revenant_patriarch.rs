use super::card_index;

#[test]
fn revenant_patriarch_intervening_mana_spent() {
    baylee_card_testkit::card_tests::spent::check(
        card_index("942f6260-055e-4cc7-bec6-3a46fd4b048e"),
        baylee_core::mana::ManaColor::Black,
        baylee_core::mana::ManaColor::White,
        5,
    );
}
