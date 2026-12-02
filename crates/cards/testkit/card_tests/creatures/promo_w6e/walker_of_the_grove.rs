//! `crates/cards/sets/2008/src/mor/walker_of_the_grove.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn walker_of_the_grove() -> CardIndex {
    card_index("02d69413-e040-46b1-8f58-69bde666329d")
}

#[test]
fn walker_of_the_grove_evoke_leaves_four_four_elemental_token() {
    let (mut e, p0, _p1) = cr_start(Duel::new(SEED, forest()).hand(0, &[walker_of_the_grove()]));
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, walker_of_the_grove());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, walker_of_the_grove()).is_none());
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (4, 4));
}
