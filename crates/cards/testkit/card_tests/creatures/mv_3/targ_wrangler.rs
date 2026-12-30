use super::card_index;

#[test]
fn targ_wrangler_after_departure() {
    baylee_card_testkit::card_tests::departure::attack(
        card_index("a066eeb1-61fc-448b-bbab-650d672652ad"),
        baylee_card_testkit::card_tests::departure::Check::Attacked,
    );
}
