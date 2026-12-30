use super::card_index;

#[test]
fn angelic_sell_sword_after_departure() {
    baylee_card_testkit::card_tests::departure::attack(
        card_index("60c77b18-c111-4e16-ad19-2ef32582cd9e"),
        baylee_card_testkit::card_tests::departure::Check::Power,
    );
}
