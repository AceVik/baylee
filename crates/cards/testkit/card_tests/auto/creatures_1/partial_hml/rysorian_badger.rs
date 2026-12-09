use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::CREMATE;

#[test]
fn rysorian_badger_counts_only_the_graveyard_target_still_legal_at_resolution() {
    let badger_card = card_index("cf9fc317-3184-4999-84ef-945a8842096e");
    let mut engine = lk::game_now(
        SEED,
        &[badger_card, swamp()],
        &[],
        &[CREMATE],
        &[grizzly_bears(), gray_ogre()],
    );
    let bears = hand_to_graveyard(&mut engine, lk::P1, grizzly_bears());
    let ogre = hand_to_graveyard(&mut engine, lk::P1, gray_ogre());
    let badger = lk::obj(&engine, lk::P0, badger_card);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            lk::P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(badger, Defender::Player(lk::P1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    lk::aim(&mut engine, &[bears, ogre], &[]);
    let Pending::Priority { player, .. } = engine.pending() else {
        panic!("expected priority before the attack trigger resolves");
    };
    assert_eq!(*player, lk::P0);
    tap_all_mana(&mut engine, lk::P0);
    cast_with_floating(&mut engine, lk::P0, CREMATE);
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P0),
    );
    assert_eq!(engine.state().object(bears).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().object(ogre).unwrap().zone, Zone::Graveyard);
    lk::yes_no(&mut engine, true);
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(engine.state().object(ogre).unwrap().zone, Zone::Exile);
    assert_eq!(lk::life(&engine, lk::P0), 21);
    assert_eq!(lk::life(&engine, lk::P1), 20);
}
