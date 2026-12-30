use super::card_index;

#[test]
fn oko_lorwyn_liege_ruling() {
    baylee_card_testkit::card_tests::grants::emblem(card_index(
        "a0c956dc-d7de-4f11-b76f-7537fbee1731",
    ));
}
