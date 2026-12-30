use super::card_index;

#[test]
fn rise_of_the_witch_king_gathers_choices() {
    baylee_card_testkit::card_tests::simultaneous::sacrifice(card_index(
        "3c86541c-3601-4a38-8872-39705e41303a",
    ));
}
