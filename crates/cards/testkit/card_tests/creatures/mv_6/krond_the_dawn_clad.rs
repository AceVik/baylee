use super::card_index;

#[test]
fn krond_the_dawn_clad_after_departure() {
    baylee_card_testkit::card_tests::departure::attack(
        card_index("62ca69ed-ebd3-4e84-b17a-4bcc9488f8b3"),
        baylee_card_testkit::card_tests::departure::Check::Enchanted,
    );
}
