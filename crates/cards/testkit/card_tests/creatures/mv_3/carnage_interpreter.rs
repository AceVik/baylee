use super::card_index;

#[test]
fn carnage_interpreter_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("4bc79fb3-81bb-42ed-9bbb-93f8cede3094"),
        4,
    );
}
