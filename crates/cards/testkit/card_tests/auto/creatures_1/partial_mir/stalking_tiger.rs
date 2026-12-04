use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn stalking_tiger_limits_only_its_own_blockers_to_one() {
    let tiger_card = card_index("e6af1429-276f-41a8-88d0-062661dc0cd4");
    let (attacker, defender) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[tiger_card, grizzly_bears()],
        &[grizzly_bears(), llanowar_elves(), wild_elephant()],
        &[],
        &[],
    );
    let tiger = lk::obj(&engine, attacker, tiger_card);
    let other_attacker = lk::obj(&engine, attacker, grizzly_bears());
    let bear = lk::obj(&engine, defender, grizzly_bears());
    let elves = lk::obj(&engine, defender, llanowar_elves());
    let elephant = lk::obj(&engine, defender, wild_elephant());

    let offer = lk::attack(&mut engine, &[tiger, other_attacker]);
    for blocker in [bear, elves, elephant] {
        assert!(lk::may_block(&offer, blocker, tiger));
        assert!(lk::may_block(&offer, blocker, other_attacker));
    }

    let two_on_tiger = PlayerAction::DeclareBlockers {
        blockers: vec![(bear, tiger), (elves, tiger)],
    };
    assert!(engine.apply(defender, two_on_tiger).is_err());
    lk::block(
        &mut engine,
        &[
            (bear, tiger),
            (elves, other_attacker),
            (elephant, other_attacker),
        ],
    );

    let declarations = &engine.state().combat.blockers;
    assert_eq!(declarations.len(), 3);
    assert_eq!(
        declarations
            .iter()
            .filter(|block| block.attacker == tiger)
            .count(),
        1
    );
}
