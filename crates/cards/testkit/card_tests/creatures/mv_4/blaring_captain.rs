use super::card_index;

#[test]
fn blaring_captain_offers_the_search() {
    baylee_card_testkit::card_tests::search_consent::check(
        card_index("1675476c-25b1-46c2-81ce-fef9a2360bcc"),
        Some(baylee_core::generated::index::BLARING_RECRUITER),
    );
}
