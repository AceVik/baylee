use super::card_index;

#[test]
fn surging_dementia_ripple_order() {
    baylee_card_testkit::card_tests::grants::ripple(
        card_index("dd7f46c2-98f7-46e6-92ce-51fa95d2f0c8"),
        false,
        true,
    );
}
