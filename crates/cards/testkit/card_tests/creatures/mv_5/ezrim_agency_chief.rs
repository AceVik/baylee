use super::card_index;

#[test]
fn ezrim_agency_chief_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("ddcd8a0a-7ac3-4400-a16f-8bb5aa50994e"),
        2,
    );
}
