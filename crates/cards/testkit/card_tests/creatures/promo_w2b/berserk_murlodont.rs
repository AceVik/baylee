//! `crates/cards/sets/2003/src/lgn/berserk_murlodont.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn berserk_murlodont() -> CardIndex {
    card_index("a762e8cb-9d33-41fc-b2e8-0c5ad4d7268e")
}

/// Berserk Murlodont ({4}{G} 3/3 Beast):
/// "Whenever a Beast becomes blocked, it gets +1/+1 until end of turn for each
/// creature blocking it."
#[test]
fn berserk_murlodont_pumps_any_blocked_beast_by_blocker_count_and_ignores_non_beasts() {
    // A Beast blocked by two creatures gets +2/+2 (3/3 -> 5/5) and kills both blockers.
    let mut e = lk::game(
        SEED,
        &[berserk_murlodont(), index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES, index::MERFOLK_OF_THE_PEARL_TRIDENT],
        &[],
        &[],
    );
    let murlodont = lk::obj(&e, lk::P0, berserk_murlodont());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);
    let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);

    let _ = lk::attack(&mut e, &[murlodont]);
    lk::block(&mut e, &[(zombies, murlodont), (merfolk, murlodont)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, murlodont), (5, 5), "+2/+2 for two blockers");

    // Divide 5 combat damage across both blockers (3 + 2 kills both).
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseNumber(3)).unwrap();
    lk::through_combat(&mut e);

    assert!(on_battlefield(&e, lk::P0, berserk_murlodont()).is_some());
    assert!(in_graveyard(&e, lk::P1, index::SCATHE_ZOMBIES).is_some());
    assert!(in_graveyard(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT).is_some());
    assert_eq!(pt(&e, bears), (2, 2));

    // Pump expires at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, murlodont), (3, 3));

    // Symmetric: also triggers when an opponent's Beast becomes blocked; ignores non-Beasts.
    let mut e_opp = lk::game(
        SEED,
        &[berserk_murlodont(), index::MERFOLK_OF_THE_PEARL_TRIDENT],
        &[index::LEATHERBACK_BALOTH, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let my_merfolk = lk::obj(&e_opp, lk::P0, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    let my_murlodont = lk::obj(&e_opp, lk::P0, berserk_murlodont());
    let opp_baloth = lk::obj(&e_opp, lk::P1, index::LEATHERBACK_BALOTH);
    let opp_bears = lk::obj(&e_opp, lk::P1, index::GRIZZLY_BEARS);

    reach_their_main_phase(&mut e_opp, lk::P1);
    let _ = lk::attack(&mut e_opp, &[opp_baloth, opp_bears]);
    lk::block(
        &mut e_opp,
        &[(my_merfolk, opp_baloth), (my_murlodont, opp_bears)],
    );
    lk::settle(&mut e_opp);

    assert_eq!(pt(&e_opp, opp_baloth), (5, 6), "opponent's Beast got +1/+1");
    assert_eq!(pt(&e_opp, opp_bears), (2, 2), "non-Beast Bear stayed 2/2");
}
