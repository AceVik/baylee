//! Betor, Ancestor's Voice: life gained and life lost in one turn, each with
//! its own target.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("990b5e12-6e04-4832-9d64-87278f12cbda")
}

/// "Put a number of +1/+1 counters on up to one other target creature you
/// control equal to the amount of life you gained this turn. Return up to one
/// target creature card with mana value less than or equal to the amount of
/// life you lost this turn from your graveyard to the battlefield."
#[test]
fn it_counts_the_life_of_the_turn() {
    let (bears, elves) = (index::GRIZZLY_BEARS, index::LLANOWAR_ELVES);
    let (angel, bolt) = (index::SERRA_ANGEL, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[elves, angel, bolt], &[]);
    let (betor, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    let small = kit::into_graveyard(&mut e, P0, elves);
    let big = kit::into_graveyard(&mut e, P0, angel);
    strike(&mut e, &[betor]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P0), 23, "lifelink");
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[], &[P0]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[mine], &[]);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("the second target, got {:?}", e.pending());
    };
    assert!(options.contains(&small));
    assert!(!options.contains(&big), "five is more than the three lost");
    kit::aim(&mut e, &[small], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, mine), (5, 5), "three life gained");
    assert_eq!(kit::zone_of(&e, small), Zone::Battlefield);
    assert_eq!(kit::life(&e, P1), 17);
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}
