use super::card_index;

#[test]
fn disorder_in_the_court_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::exile(card_index(
        "5e7586dd-d42e-4ac6-adb8-d46b6cdef923",
    ));
}
