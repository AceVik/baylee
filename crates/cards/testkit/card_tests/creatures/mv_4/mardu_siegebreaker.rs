//! Mardu Siegebreaker: one copy of the exiled card for each opponent, each
//! attacking that opponent, until the end step.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1f82e4b9-e67f-4f34-ac4c-57b0b300ee42")
}

const P2: PlayerId = PlayerId::new(2);

/// Three at the table and Grizzly Bears of mine on the board: casts it and
/// exiles the Bears with it. Returns the Siegebreaker and the Bears.
fn siegebreaker() -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let bears = index::GRIZZLY_BEARS;
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[bears])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let exiled = kit::obj(&e, P0, bears);
    let mana = [
        (ManaColor::Red, 2),
        (ManaColor::White, 1),
        (ManaColor::Black, 1),
    ];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, min, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!((options.as_slice(), *min), (&[exiled][..], 0), "up to one");
    kit::aim(&mut e, &[exiled], &[]);
    kit::settle(&mut e);
    let siegebreaker = kit::obj(&e, P0, card());
    (e, siegebreaker, exiled)
}

/// "When this creature enters, exile up to one other target creature you
/// control until this creature leaves the battlefield."
#[test]
fn the_exiled_creature_comes_back_when_it_leaves() {
    let (mut e, siegebreaker, exiled) = siegebreaker();
    assert_eq!(kit::zone_of(&e, exiled), Zone::Exile);
    kill(&mut e, siegebreaker);
    assert!(on_battlefield(&e, P0, index::GRIZZLY_BEARS).is_some());
}

/// "Whenever this creature attacks, for each opponent, create a tapped token
/// that's a copy of the exiled card attacking that opponent. At the beginning
/// of your next end step, sacrifice those tokens."
#[test]
fn each_opponent_is_attacked_by_a_copy_of_their_own() {
    let (mut e, siegebreaker, _) = siegebreaker();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let attackers = vec![(siegebreaker, Defender::Player(P2))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .expect("it has haste");
    pass_until(&mut e, |e| !tokens_of(e, P0).is_empty());
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 2);
    let mut attacked = Vec::new();
    for attacker in e.state().combat.attackers() {
        if tokens.contains(&attacker.creature) {
            attacked.push(attacker.defending);
        }
    }
    assert_eq!(attacked, [Defender::Player(P1), Defender::Player(P2)]);
    for token in tokens {
        assert_eq!(pt(&e, token), (2, 2), "Grizzly Bears");
        assert!(kit::tapped(&e, token));
    }
    kit::through_combat(&mut e);
    assert_eq!((kit::life(&e, P1), kit::life(&e, P2)), (18, 14));
    assert_eq!(tokens_of(&e, P0).len(), 2, "not before the end step");
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(tokens_of(&e, P0).is_empty());
}
