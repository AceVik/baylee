use super::card_index;

#[test]
fn tivit_seller_of_secrets_separate_investigations() {
    baylee_card_testkit::card_tests::investigations::enter(
        card_index("f4e0b557-4f80-4b7c-bfcc-6d4c468faf2e"),
        2,
    );
}
