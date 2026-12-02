//! `cards/instants/mv_2/harvest_pyre.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "00e36265-0cd8-4084-adf5-d1ed44f0d689"
fn harvest_pyre() -> CardIndex {
    card_index("00e36265-0cd8-4084-adf5-d1ed44f0d689")
}

/// Harvest Pyre (`{1}{R}`): exiles X cards from your graveyard as an additional
/// cost and deals X damage to target creature.
#[test]
fn harvest_pyre_exiles_x_from_graveyard_and_deals_x_to_target_creature() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::OBSIANUS_GOLEM],
        &[harvest_pyre(), index::SHOCK, index::FOREST, index::MOUNTAIN],
        &[],
    );
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);
    let gy_a = hand_to_graveyard(&mut engine, P0, index::SHOCK);
    let gy_b = hand_to_graveyard(&mut engine, P0, index::FOREST);
    let gy_c = hand_to_graveyard(&mut engine, P0, index::MOUNTAIN);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, P0, harvest_pyre());

    let mut remaining = vec![gy_a, gy_b, gy_c];
    for _ in 0..10 {
        match engine.pending().clone() {
            Pending::ChooseNumber { player, max, .. } => {
                assert_eq!(player, P0);
                assert_eq!(max, 3, "X capped by 3 cards in P0's graveyard");
                engine.apply(P0, PlayerAction::ChooseNumber(3)).unwrap();
            }
            Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[golem], &[]),
            Pending::ChooseCards { max, .. } => {
                let take = usize::from(max).min(remaining.len());
                let pick: Vec<ObjectId> = remaining.drain(..take).collect();
                engine
                    .apply(P0, PlayerAction::ChooseObjects { objects: pick })
                    .unwrap();
            }
            Pending::Priority { .. } => break,
            other => panic!("unexpected prompt during Harvest Pyre: {other:?}"),
        }
    }
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, gy_a), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, gy_b), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, gy_c), Zone::Exile);
    assert_eq!(lk::damage_on(&engine, golem), 3);
}
