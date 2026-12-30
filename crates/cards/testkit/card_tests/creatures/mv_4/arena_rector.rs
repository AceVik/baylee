//! The death trigger can offer exile only while its card is there.
use baylee_card_testkit::card_tests::creatures::{card_index, exile_after_death};

#[test]
fn arena_rector_must_be_available_to_exile() {
    exile_after_death(card_index("6a23963c-21dc-4d21-8d28-5abad7f859a1"));
}
