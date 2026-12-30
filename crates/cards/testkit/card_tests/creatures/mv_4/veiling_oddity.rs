use super::card_index;

#[test]
fn veiling_oddity_late_blocking_rule() {
    baylee_card_testkit::card_tests::blocking_rule::later(
        card_index("5297c493-59ec-43e9-9980-8ae03e3264d8"),
        baylee_card_testkit::card_tests::blocking_rule::Source::Suspend,
    );
}
