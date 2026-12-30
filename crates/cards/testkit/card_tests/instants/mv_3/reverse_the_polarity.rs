use super::card_index;

#[test]
fn reverse_the_polarity_late_blocking_rule() {
    baylee_card_testkit::card_tests::blocking_rule::later(
        card_index("4499d8cd-d090-4acc-a1d9-3d9d9b6ef768"),
        baylee_card_testkit::card_tests::blocking_rule::Source::Modal,
    );
}
