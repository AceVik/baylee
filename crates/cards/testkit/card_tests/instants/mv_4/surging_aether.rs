use super::card_index;

#[test]
fn surging_aether_ripple_order() {
    baylee_card_testkit::card_tests::grants::ripple(
        card_index("060b1a76-22a4-48a5-a353-4d0501367956"),
        true,
        false,
    );
}
