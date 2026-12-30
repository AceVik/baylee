use super::card_index;

#[test]
fn rise_of_the_witch_king_gathers_choices() {
    baylee_card_testkit::card_tests::simultaneous::sacrifice(card_index(
        "3c86541c-3601-4a38-8872-39705e41303a",
    ));
}

#[test]
fn rise_of_the_witch_king_returns_another_card_to_a_caster_who_sacrificed() {
    baylee_card_testkit::card_tests::simultaneous::sacrifice_returns_another(
        card_index("3c86541c-3601-4a38-8872-39705e41303a"),
        baylee_engine::zone::Zone::Battlefield,
    );
}
