use super::card_index;

#[test]
fn piper_wright_publick_reporter_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::attack(
        card_index("1ff9598a-0dac-4437-9450-fc8134fa3740"),
        false,
    );
}
