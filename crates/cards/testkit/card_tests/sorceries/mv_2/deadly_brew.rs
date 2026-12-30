use super::card_index;

#[test]
fn deadly_brew_gathers_choices() {
    baylee_card_testkit::card_tests::simultaneous::sacrifice(card_index(
        "b831d3f8-07ce-4172-ba29-213cac414c9a",
    ));
}

#[test]
fn deadly_brew_returns_another_card_to_a_caster_who_sacrificed() {
    baylee_card_testkit::card_tests::simultaneous::sacrifice_returns_another(
        card_index("b831d3f8-07ce-4172-ba29-213cac414c9a"),
        baylee_engine::zone::Zone::Hand,
    );
}
