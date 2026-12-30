use super::card_index;

#[test]
fn constable_odo_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("74b58f31-7634-4b51-a900-6fbfccfb3cd2"),
        2,
    );
}
