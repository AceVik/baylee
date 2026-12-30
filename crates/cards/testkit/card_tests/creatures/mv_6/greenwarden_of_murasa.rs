//! The death trigger can offer exile only while its card is there.
use baylee_card_testkit::card_tests::creatures::{card_index, exile_after_death};

#[test]
fn greenwarden_of_murasa_must_be_available_to_exile() {
    exile_after_death(card_index("2facb1b3-4522-4610-a0ab-29ac53ca7fcd"));
}
