use super::card_index;

#[test]
fn deadly_brew_gathers_choices() {
    baylee_card_testkit::card_tests::simultaneous::sacrifice(card_index(
        "b831d3f8-07ce-4172-ba29-213cac414c9a",
    ));
}
