use super::card_index;

#[test]
fn sophina_spearsage_deserter_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::attack(
        card_index("095dabda-4570-4764-8d62-4a29eb19d3e6"),
        true,
    );
}
