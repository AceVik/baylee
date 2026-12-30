use super::card_index;

#[test]
fn everflame_eidolon_after_departure() {
    baylee_card_testkit::card_tests::departure::bestow(
        card_index("2c6b2f4a-4e0e-4dc1-92a8-c07e5cbba5f4"),
        false,
    );
}
