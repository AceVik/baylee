use super::card_index;

#[test]
fn tetsuo_imperial_champion_after_departure() {
    baylee_card_testkit::card_tests::departure::attack(
        card_index("1111e042-0bce-4819-ab42-9912aed4d930"),
        baylee_card_testkit::card_tests::departure::Check::Modal,
    );
}
