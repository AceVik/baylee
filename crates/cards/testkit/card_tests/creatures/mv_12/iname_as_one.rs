//! The death trigger can offer exile only while its card is there.
use baylee_card_testkit::card_tests::creatures::{card_index, exile_after_death};

#[test]
fn iname_as_one_must_be_available_to_exile() {
    exile_after_death(card_index("865e569b-6999-4a03-ad02-4bfd595d5820"));
}
