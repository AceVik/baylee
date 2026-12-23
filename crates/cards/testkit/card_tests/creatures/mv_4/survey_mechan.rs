//! Survey Mechan: cheaper with every land of another name.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const MECHAN: CardIndex = index::SURVEY_MECHAN;
const LANDS: [CardIndex; 4] = [index::FOREST, index::FOREST, index::ISLAND, index::SWAMP];

/// "This ability costs {X} less to activate, where X is the number of
/// differently named lands you control": two Forests are one name. "It deals 3
/// damage to any target. Target player draws three cards and gains 3 life."
#[test]
fn three_names_are_three_mana_less() {
    let board = [&[MECHAN][..], &LANDS].concat();
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    let field = state.zones.list(ZoneLocation::Battlefield).to_vec();
    for id in field {
        let _ = state.set_tapped(id, true);
    }
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 6)]);
    assert!(!kit::offered(&e, MECHAN, P0, 0));
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    assert!(kit::offered(&e, MECHAN, P0, 0));
    let (mechan, hand) = (kit::obj(&e, P0, MECHAN), kit::cards_in_hand(&e, P0));
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: mechan,
            ability_index: 0,
        },
    )
    .unwrap();
    for target in [P1, P0] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        kit::aim(&mut e, &[], &[target]);
    }
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (23, 17));
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 3);
    assert_eq!(
        (kit::pool_total(&e, P0), kit::zone_of(&e, mechan)),
        (0, Zone::Graveyard)
    );
}
