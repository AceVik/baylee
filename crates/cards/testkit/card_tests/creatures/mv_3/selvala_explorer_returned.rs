use super::card_index;

#[test]
fn selvala_explorer_returned_ruling() {
    baylee_card_testkit::card_tests::grants::parley(card_index(
        "b628a39b-c923-473d-900a-1617f47ecb76",
    ));
}
