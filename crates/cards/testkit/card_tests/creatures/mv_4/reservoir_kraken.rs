use super::card_index;

#[test]
fn reservoir_kraken_after_departure() {
    baylee_card_testkit::card_tests::departure::untapped(
        card_index("42e4d4d8-e4e0-4cf8-a6d0-887a17513280"),
        baylee_card_testkit::card_tests::departure::When::Combat,
    );
}
