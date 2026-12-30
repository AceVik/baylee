use super::card_index;

#[test]
fn cosmotronic_wave_late_blocking_rule() {
    baylee_card_testkit::card_tests::blocking_rule::later(
        card_index("079ac521-9414-46c1-acd9-2ff2ff047d22"),
        baylee_card_testkit::card_tests::blocking_rule::Source::Damage,
    );
}
