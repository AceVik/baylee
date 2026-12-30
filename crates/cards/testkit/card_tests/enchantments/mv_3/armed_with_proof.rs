use super::card_index;

#[test]
fn armed_with_proof_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("b401a490-d25f-4029-bb91-8999e140c6a1"),
        2,
    );
}
