use super::card_index;

#[test]
fn resonance_technician_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("ec8a4b26-633a-4e88-aa8a-82e9704b3439"),
        2,
    );
}
