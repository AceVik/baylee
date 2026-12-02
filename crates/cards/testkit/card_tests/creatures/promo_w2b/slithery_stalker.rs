//! `crates/cards/sets/2002/src/tor/slithery_stalker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn slithery_stalker() -> CardIndex {
    card_index("0c31edd0-a471-4994-8209-b0a7370fc27b")
}

/// Slithery Stalker ({1}{B}{B} 1/1 Nightmare Horror, Swampwalk):
/// ETB exiles target green or white creature an opponent controls; LTB returns
/// it under its owner's control; swampwalk makes it unblockable against a Swamp.
#[test]
fn slithery_stalker_has_swampwalk_and_exiles_opponents_green_or_white_creature_until_ltb() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::SAVANNAH_LIONS, index::SCATHE_ZOMBIES, swamp()],
        &[slithery_stalker(), index::LIGHTNING_BOLT],
        &[],
    );
    let my_bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let opp_lions = lk::obj(&e, lk::P1, index::SAVANNAH_LIONS);
    let opp_zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, slithery_stalker());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(
        options.contains(&opp_lions),
        "opponent's white creature is legal"
    );
    assert!(
        !options.contains(&opp_zombies),
        "black creature is excluded"
    );
    assert!(
        !options.contains(&my_bears),
        "your own green creature is excluded"
    );

    lk::aim(&mut e, &[opp_lions], &[]);
    lk::settle(&mut e);

    let stalker = lk::obj(&e, lk::P0, slithery_stalker());
    assert!(keywords(&e, stalker).contains(KeywordSet::SWAMPWALK));
    assert!(on_battlefield(&e, lk::P1, index::SAVANNAH_LIONS).is_none());
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P1)).len(), 1);

    // Next turn, Swampwalk prevents Scathe Zombies from blocking while P1 controls a Swamp.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[stalker]);
    assert!(
        !lk::may_block(&offer, opp_zombies, stalker),
        "Swampwalk makes Slithery Stalker unblockable while defender controls a Swamp"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19);

    // Killing Slithery Stalker returns Savannah Lions to P1's battlefield.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[stalker], &[]);
    assert!(in_graveyard(&e, lk::P0, slithery_stalker()).is_some());
    assert!(on_battlefield(&e, lk::P1, index::SAVANNAH_LIONS).is_some());
}
