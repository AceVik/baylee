use super::*;
use baylee_core::generated::{index, subtypes::creature};
use legends_kit::{self as lk, P0};

#[test]
fn becoming_an_artifact_creature_keeps_earlier_types() {
    let card = card_index("d2ba20a0-7c08-49ed-b960-4b3154a8c025");
    let mut e = lk::game_now(
        SEED,
        &[card, index::MARCH_OF_THE_MACHINES, index::IMAGECRAFTER],
        &[],
        &[],
        &[],
    );
    let id = lk::obj(&e, P0, card);
    activate(&mut e, P0, index::IMAGECRAFTER, 0);
    lk::aim(&mut e, &[id], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    e.apply(P0, PlayerAction::ChooseSubtype(creature::GOBLIN))
        .unwrap();
    lk::settle(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    lk::use_ability(&mut e, P0, card, 1, &[], &[]);
    let c = e.state().object(id).unwrap().characteristics();
    assert!(c.subtypes.contains(creature::GOBLIN));
    assert!(c.subtypes.contains(creature::CONSTRUCT));
    assert_eq!(pt(&e, id), (3, 3));
    assert!(keywords(&e, id).contains(KeywordSet::FLYING));
}
