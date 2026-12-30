use super::card_index;
use baylee_card_testkit::card_tests::simultaneous;

#[test]
fn liliana_of_the_veil_gathers_choices() {
    baylee_card_testkit::card_tests::simultaneous::hand(
        card_index("0ba134d8-ee7d-48ec-8dc6-57942b8e9261"),
        simultaneous::Hand::Liliana,
    );
}
