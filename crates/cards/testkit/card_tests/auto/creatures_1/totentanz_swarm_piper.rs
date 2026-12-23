//! `cards/2023-q3/src/woe/totentanz_swarm_piper.rs`, played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

fn totentanz() -> CardIndex {
    card_index("cfa46f8f-b3ec-4ee0-acdd-622f3177e02a")
}

/// A game where both players have a Rat, `attacker` attacks with theirs, and
/// player 0 holds priority with {1}{B} floating while the attack stands.
#[track_caller]
fn a_rat_attacks_for(attacker: PlayerId, revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[totentanz(), index::BOG_RATS],
        &[index::BOG_RATS],
        &[],
        &[],
    );
    if attacker == P1 {
        reach_their_main_phase(&mut e, P1);
    }
    let rat = lk::obj(&e, attacker, index::BOG_RATS);
    let defender = if attacker == P0 { P1 } else { P0 };
    assert!(lk::attackers_offered(&mut e).contains(&rat));
    e.apply(
        attacker,
        PlayerAction::DeclareAttackers {
            attackers: vec![(rat, Defender::Player(defender))],
        },
    )
    .unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Black, 1)],
    );
    (e, rat)
}

/// "{1}{B}: Target attacking Rat **you control** gains deathtouch until end of
/// turn." An opponent's attacking Rat is no target, and with no other the
/// ability cannot be activated (CR 602.2b, 601.2c). Below rules revision 6 it
/// was one.
#[test]
fn only_your_own_attacking_rat_gains_deathtouch() {
    let (mut e, rat) = a_rat_attacks_for(P0, 6);
    assert!(!keywords(&e, rat).contains(KeywordSet::DEATHTOUCH));
    lk::use_ability(&mut e, P0, totentanz(), 1, &[rat], &[]);
    assert!(keywords(&e, rat).contains(KeywordSet::DEATHTOUCH));

    let offered = |revision: u16| {
        let (e, _) = a_rat_attacks_for(P1, revision);
        lk::offered(&e, totentanz(), P0, 1)
    };
    assert!(!offered(6));
    assert!(offered(5), "a recorded game keeps its offer");
}

/// "Whenever Totentanz or another nontoken creature you control dies, create a
/// 1/1 black Rat creature token with 'This token can't block.'"
#[test]
fn a_dying_nontoken_creature_leaves_a_rat_that_cannot_block() {
    let mut e = lk::game_at(
        6,
        SEED,
        &[totentanz(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[bears], &[]);
    let tokens: Vec<ObjectId> = e
        .state()
        .battlefield_seen()
        .filter(|&id| e.state().object(id).is_some_and(|o| o.token.is_some()))
        .collect();
    let [rat] = tokens[..] else {
        panic!("one Rat token, got {tokens:?}")
    };
    assert_eq!(pt(&e, rat), (1, 1));
    assert_eq!(e.state().object(rat).unwrap().controller, P0);

    reach_their_main_phase(&mut e, P1);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    let blocks = lk::attack(&mut e, &[giant]);
    assert!(lk::may_block(&blocks, lk::obj(&e, P0, totentanz()), giant));
    assert!(!lk::may_block(&blocks, rat, giant), "this token can't block");
}
