use super::card_index;

#[test]
fn dan_lewis_ruling() {
    baylee_card_testkit::card_tests::grants::equip(card_index(
        "b84ab039-901e-4635-b57e-3f2dac239f38",
    ));
}
