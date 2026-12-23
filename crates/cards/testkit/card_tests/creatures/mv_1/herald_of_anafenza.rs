//! Herald of Anafenza, played: the Warrior comes with the activation, before the counter.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("889d1056-4d3d-42f0-96f2-16529a4a94e3")
}

#[test]
fn its_own_outlast_calls_a_warrior_and_another_one_does_not() {
    let mut e = kit::game_now(SEED, &[card(), index::DISOWNED_ANCESTOR], &[], &[], &[]);
    let herald = kit::obj(&e, P0, card());
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    kit::float(&mut e, P0, &[(ManaColor::Black, 2), (ManaColor::White, 3)]);
    kit::use_ability(&mut e, P0, index::DISOWNED_ANCESTOR, 0, &[], &[]);
    assert!(tokens_of(&e, P0).is_empty(), "this creature's only");
    activate(&mut e, P0, card(), 0);
    pass_until(&mut e, |e| !tokens_of(e, P0).is_empty());
    assert_eq!(
        counters_on(&e, herald, p1p1),
        0,
        "its outlast is still on the stack"
    );
    kit::settle(&mut e);
    assert_eq!(
        (counters_on(&e, herald, p1p1), tokens_of(&e, P0).len()),
        (1, 1)
    );
    assert_eq!(pt(&e, tokens_of(&e, P0)[0]), (1, 1));
}
