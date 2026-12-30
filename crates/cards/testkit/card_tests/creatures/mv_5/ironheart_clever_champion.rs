use super::card_index;

#[test]
fn ironheart_clever_champion_ruling() {
    baylee_card_testkit::card_tests::grants::improvise(card_index(
        "df3d5b86-7b75-4df9-8985-7159cde12261",
    ));
}
