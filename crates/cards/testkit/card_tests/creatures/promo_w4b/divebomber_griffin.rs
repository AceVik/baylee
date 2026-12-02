//! `crates/cards/sets/2005/src/rav/divebomber_griffin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn divebomber_griffin() -> CardIndex {
    card_index("11e84e48-0f18-41b6-9f2a-30c64aecf9a7")
}

/// Divebomber Griffin ({3}{W}{W} 3/2 Griffin):
/// "Flying."
/// "{T}, Sacrifice this creature: It deals 3 damage to target attacking or
/// blocking creature."
#[test]
fn divebomber_griffin_sacrifices_to_deal_3_to_attacking_creature_only() {
    let mut e = lk::game(
        SEED,
        &[divebomber_griffin()],
        &[index::HILL_GIANT, index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    let griffin = lk::obj(&e, lk::P0, divebomber_griffin());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    assert!(keywords(&e, griffin).contains(KeywordSet::FLYING));
    // Outside combat, no attacking or blocking creatures exist -> ability not offered.
    assert!(!lk::offered(&e, divebomber_griffin(), lk::P0, 0));

    // P1 attacks with Hill Giant, leaving Scathe Zombies back.
    reach_their_main_phase(&mut e, lk::P1);
    lk::attack(&mut e, &[giant]);
    lk::block(&mut e, &[]);
    // Advance to P0's priority during DeclareBlockers (before combat damage).
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );

    activate(&mut e, lk::P0, divebomber_griffin(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&giant), "attacking Hill Giant is legal");
    assert!(
        !options.contains(&zombies),
        "non-attacking Scathe Zombies is excluded"
    );
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, griffin), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, lk::P0),
        20,
        "Hill Giant died before combat damage"
    );
}
