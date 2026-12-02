#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn mogg_infestation_creates_two_goblins_per_creature_that_died() {
    let mut e = prepared(
        &[index::MOGG_INFESTATION],
        &[],
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
    );
    cast_from_hand(&mut e, P0, index::MOGG_INFESTATION);
    e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    pass_until(&mut e, stack_is_empty);
    let tokens: usize = e
        .state()
        .battlefield_seen()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == P1
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::GOBLIN)
            })
        })
        .count();
    assert_eq!(tokens, 4);
}

#[test]
fn mogg_infestation_creates_zero_tokens_when_exile_replacement_stops_dying() {
    let mut e = prepared(
        &[index::MOGG_INFESTATION],
        &[index::REST_IN_PEACE],
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
    );
    let bears = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();
    cast_from_hand(&mut e, P0, index::MOGG_INFESTATION);
    e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, bears), Zone::Exile);
    let tokens: usize = e
        .state()
        .battlefield_seen()
        .filter(|id| {
            e.state()
                .object(*id)
                .is_some_and(|o| o.controller == P1 && o.card.is_none())
        })
        .count();
    assert_eq!(tokens, 0, "exiled creatures did not die, so 0 Goblins");
}
