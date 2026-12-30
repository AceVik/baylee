use super::card_index;

#[test]
fn concussive_bolt_late_blocking_rule() {
    baylee_card_testkit::card_tests::blocking_rule::later(
        card_index("e99958bf-458c-403b-aae2-91d60c055ee2"),
        baylee_card_testkit::card_tests::blocking_rule::Source::Metalcraft,
    );
}
