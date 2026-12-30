use super::card_index;
use baylee_card_testkit::card_tests::simultaneous;

#[test]
fn mindleech_ghoul_gathers_choices() {
    baylee_card_testkit::card_tests::simultaneous::hand(
        card_index("e0f47fe2-9e97-400e-98c1-a80ca8be66f3"),
        simultaneous::Hand::Ghoul,
    );
}
