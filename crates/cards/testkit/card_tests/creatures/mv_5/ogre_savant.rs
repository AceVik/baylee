use super::card_index;

#[test]
fn ogre_savant_intervening_mana_spent() {
    baylee_card_testkit::card_tests::spent::check(
        card_index("2ce12817-a7b5-475a-87d0-718d77349a6d"),
        baylee_core::mana::ManaColor::Red,
        baylee_core::mana::ManaColor::Blue,
        5,
    );
}
