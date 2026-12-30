use super::card_index;

#[test]
fn keeper_of_keys_late_blocking_rule() {
    baylee_card_testkit::card_tests::blocking_rule::later(
        card_index("1fa0f877-e26c-4a26-8c69-4bf8fcdd30b5"),
        baylee_card_testkit::card_tests::blocking_rule::Source::Monarch,
    );
}
