use super::card_index;

#[test]
fn replicating_ring_night_after_departure() {
    baylee_card_testkit::card_tests::departure::night(card_index(
        "1ff00f5b-4bf9-4724-8bb5-6b9a9eb0ec7f",
    ));
}
