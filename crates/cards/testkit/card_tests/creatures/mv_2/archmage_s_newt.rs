use super::card_index;

#[test]
fn archmage_s_newt_saddled_after_departure() {
    baylee_card_testkit::card_tests::departure::saddle(card_index(
        "75ffebc4-8db9-4de6-a330-e3f41cdccecc",
    ));
}
