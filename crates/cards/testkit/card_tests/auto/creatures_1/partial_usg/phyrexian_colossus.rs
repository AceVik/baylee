use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn phyrexian_colossus_requires_three_blockers_if_blocked() {
    let colossus_card = card_index("caab555c-7852-418a-bdc3-f908af7e0932");
    let (attacker, defender) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[colossus_card],
        &[grizzly_bears(), wild_elephant(), llanowar_elves()],
        &[],
        &[],
    );
    let colossus = lk::obj(&engine, attacker, colossus_card);
    let blockers = [grizzly_bears(), wild_elephant(), llanowar_elves()]
        .map(|card| (lk::obj(&engine, defender, card), colossus));
    let offer = lk::attack(&mut engine, &[colossus]);
    for (blocker, _) in blockers {
        assert!(lk::may_block(&offer, blocker, colossus));
    }

    for count in [1, 2] {
        let action = PlayerAction::DeclareBlockers {
            blockers: blockers[..count].to_vec(),
        };
        assert!(
            engine.apply(defender, action).is_err(),
            "a declaration with {count} blockers was accepted"
        );
    }
    lk::block(&mut engine, &blockers);
    assert_eq!(engine.state().combat.blockers.len(), 3);
}
