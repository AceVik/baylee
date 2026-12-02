//! `cards/sets/2001/src/ody/aura_graft.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::aura_kit as ak;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "00317e4f-0228-469a-9789-fb6c39976860"
fn aura_graft() -> CardIndex {
    card_index("00317e4f-0228-469a-9789-fb6c39976860")
}

/// `Aura Graft` ({1}{U}): gains indefinite control of target attached Aura and
/// attaches it to another legal permanent it can enchant.
#[test]
fn aura_graft_gains_control_of_aura_and_moves_it_to_another_permanent() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[aura_graft()],
        &[holy_strength()],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    reach_their_main_phase(&mut engine, P1);
    let aura = ak::cast_aura(
        &mut engine,
        P1,
        holy_strength(),
        giant,
        &[(ManaColor::White, 1)],
    );
    assert_eq!(ak::controller_of(&engine, aura), P1);
    assert_eq!(ak::attached_to(&engine, aura), Some(giant));
    assert_eq!(pt(&engine, giant), (4, 5));
    assert_eq!(pt(&engine, bears), (2, 2));

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, aura_graft());

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Aura target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![aura],
        "only the attached Aura is a legal target"
    );
    lk::aim(&mut engine, &[aura], &[]);

    pass_until(&mut engine, ak::asks_for_a_permanent);
    let offered = ak::choose_among(&mut engine, P0, bears);
    assert!(
        !offered.contains(&giant),
        "must attach to another permanent, excluding current host: {offered:?}"
    );
    assert!(offered.contains(&bears));
    lk::settle(&mut engine);

    assert_eq!(
        ak::controller_of(&engine, aura),
        P0,
        "caster gains control of the Aura"
    );
    assert_eq!(
        ak::attached_to(&engine, aura),
        Some(bears),
        "Aura moved to the new creature"
    );
    assert_eq!(pt(&engine, bears), (3, 4), "new host receives +1/+2");
    assert_eq!(pt(&engine, giant), (3, 3), "old host loses +1/+2");

    reach_their_main_phase(&mut engine, P0);
    assert_eq!(
        ak::controller_of(&engine, aura),
        P0,
        "control change persists past end of turn"
    );
}
