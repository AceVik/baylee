//! `crates/cards/sets/2005/src/rav/mortipede.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn mortipede() -> CardIndex {
    card_index("a5122d52-cebc-435b-a077-cc64376d7a86")
}

/// Mortipede ({3}{B} 4/1 Insect):
/// "{2}{G}: All creatures able to block this creature this turn do so."
#[test]
fn mortipede_forces_all_able_creatures_to_block_it() {
    let mut e = lk::game(
        SEED,
        &[mortipede()],
        &[index::GRIZZLY_BEARS, index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    let mortipede_id = lk::obj(&e, lk::P0, mortipede());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    // Activate {2}{G}: all able blockers must block Mortipede this turn.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    lk::use_ability(&mut e, lk::P0, mortipede(), 0, &[], &[]);

    let offer = lk::attack(&mut e, &[mortipede_id]);
    assert!(lk::may_block(&offer, bears, mortipede_id));
    assert!(lk::may_block(&offer, zombies, mortipede_id));

    // Blocking with 0 creatures or only 1 of the 2 able creatures must be rejected.
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "0 blockers rejected when able creatures exist"
    );
    assert!(
        e.apply(
            lk::P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bears, mortipede_id)],
            },
        )
        .is_err(),
        "partial block rejected when another creature can also block"
    );

    // Blocking with both able creatures is accepted; divide 4 damage as 2 + 2 to kill both.
    lk::block(&mut e, &[(bears, mortipede_id), (zombies, mortipede_id)]);
    for _ in 0..80 {
        if e.state().turn.phase == Phase::SecondMain {
            break;
        }
        match e.pending().clone() {
            Pending::ChooseNumber { player, .. } => {
                e.apply(player, PlayerAction::ChooseNumber(2)).unwrap();
            }
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected combat question: {other:?}"),
        }
    }

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, zombies), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, mortipede_id), Zone::Graveyard);
}
