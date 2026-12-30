use super::card_index;

#[test]
fn whiplash_vengeful_engineer_after_departure() {
    baylee_card_testkit::card_tests::departure::attack(
        card_index("00ed7aca-b3c1-4d48-acd5-b1596daeb4c3"),
        baylee_card_testkit::card_tests::departure::Check::Equipped,
    );
}
