use super::card_index;

#[test]
fn wavesifter_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("d1ec1e4e-faa6-4afc-9e00-a3327105c11b"),
        2,
    );
}
