//! Combat Celebrant: exerted once a turn for a second combat.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5e15ff93-99a0-4000-918e-4bd2c257188d")
}

/// Player 0 attacks player 1 with exactly these; nothing has blocked yet.
#[track_caller]
fn swing(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(
        attackers.iter().all(|a| able.contains(a)),
        "they may attack"
    );
    let at = |a: &ObjectId| (*a, Defender::Player(P1));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// "If this creature hasn't been exerted this turn, you may exert it as it
/// attacks": the second combat asks nothing, even untapped.
#[test]
fn it_is_exerted_once_a_turn() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[], &[]);
    let (own, other) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    swing(&mut e, &[own, other]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    kit::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        !kit::tapped(e, other) && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(kit::tapped(&e, own), "all other creatures");
    let life = kit::life(&e, P1);
    pass_until(&mut e, |e| kit::life(e, P1) < life);
    assert_eq!(kit::life(&e, P1), life - 6);
    e.dev_state_mut(P0).unwrap().set_tapped(own, false);
    swing(&mut e, &[own, other]);
    pass_until(&mut e, |e| {
        assert!(!matches!(e.pending(), Pending::YesNo { .. }), "once a turn");
        kit::life(e, P1) < life - 6
    });
    assert_eq!(kit::life(&e, P1), life - 12);
}
