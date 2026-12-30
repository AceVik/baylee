use super::card_index;

#[test]
fn hazardous_blast_late_blocking_rule() {
    baylee_card_testkit::card_tests::blocking_rule::later(
        card_index("ffd666c7-a8ca-4467-8733-878efb127268"),
        baylee_card_testkit::card_tests::blocking_rule::Source::Damage,
    );
}
