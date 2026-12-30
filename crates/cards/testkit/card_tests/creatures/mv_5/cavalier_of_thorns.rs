//! The death trigger can offer exile only while its card is there.
use baylee_card_testkit::card_tests::creatures::{card_index, exile_after_death};

#[test]
fn cavalier_of_thorns_must_be_available_to_exile() {
    exile_after_death(card_index("96b909ab-55f1-4cde-a675-2504de3da772"));
}
