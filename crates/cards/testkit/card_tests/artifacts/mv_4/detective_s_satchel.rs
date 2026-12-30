use super::card_index;

#[test]
fn detective_s_satchel_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("e4ecfccd-b8b4-4b18-b989-30de79b4971e"),
        2,
    );
}
