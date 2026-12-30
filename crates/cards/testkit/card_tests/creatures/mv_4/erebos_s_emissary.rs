use super::card_index;

#[test]
fn erebos_s_emissary_after_departure() {
    baylee_card_testkit::card_tests::departure::bestow(
        card_index("dc39c52b-9bee-4cec-a970-1867314944ef"),
        true,
    );
}
