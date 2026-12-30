use super::card_index;

#[test]
fn surging_sentinels_ripple_order() {
    baylee_card_testkit::card_tests::grants::ripple(
        card_index("0b98ae2a-56ac-485d-b064-a06e1e8d4055"),
        false,
        false,
    );
}
