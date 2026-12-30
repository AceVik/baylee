use super::card_index;

#[test]
fn ethereal_investigator_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("24038629-7c12-45ef-8ec4-0d2bb3e2265c"),
        2,
    );
}
