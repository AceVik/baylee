//! Thrasta, Tempest's Roar: {3} less for each spell cast before it this turn,
//! haste, hexproof on the turn it enters, and trample over planeswalkers.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("19d258fb-4cda-4cbb-b07a-8b4670488867")
}

fn attack_walker(e: &mut Engine<RegistryLookup>, attacker: ObjectId, walker: ObjectId) {
    assert!(kit::attackers_offered(e).contains(&attacker));
    let attackers = vec![(attacker, Defender::Planeswalker(walker))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// Two spells before it, whoever cast them, make it {4}{G}{G}.
#[test]
fn each_spell_cast_before_it_makes_it_cheaper() {
    let hand = [card(), index::ORNITHOPTER];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[index::SHOCK]);
    kit::cast_at(&mut e, P0, index::ORNITHOPTER, &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    assert!(!kit::castable(&e, P0, card()), "{{7}}{{G}}{{G}} so far");
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, index::SHOCK);
    kit::aim(&mut e, &[], &[P1]);
    pass_until(&mut e, |e| {
        stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    assert!(kit::castable(&e, P0, card()));
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::pool_total(&e, P0), 0);
    let thrasta = kit::obj(&e, P0, card());
    let hexproof = |e: &Engine<RegistryLookup>| {
        let object = e.state().object(thrasta).unwrap();
        object
            .characteristics()
            .keywords
            .contains(KeywordSet::HEXPROOF)
    };
    assert!(hexproof(&e), "it entered this turn");
    assert!(kit::attackers_offered(&mut e).contains(&thrasta), "haste");
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(!hexproof(&e), "that turn is over");
}

/// CR 702.19c: the planeswalker gets what its loyalty takes, its controller
/// the rest.
#[test]
fn it_tramples_over_the_planeswalker_it_attacks() {
    let mut e = kit::game_now(SEED, &[card()], &[index::JACE_BELEREN], &[], &[]);
    let thrasta = kit::obj(&e, P0, card());
    let jace = kit::obj(&e, P1, index::JACE_BELEREN);
    let loyalty = i32::from(counters_on(&e, jace, CounterKind::Loyalty));
    assert!((1..7).contains(&loyalty));
    attack_walker(&mut e, thrasta, jace);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, jace), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), 20 - (7 - loyalty));
}

/// An ordinary trampler stops at the planeswalker.
#[test]
fn plain_trample_does_not_reach_the_player() {
    let mut e = kit::game_now(
        SEED,
        &[index::WAR_MAMMOTH],
        &[index::JACE_BELEREN],
        &[],
        &[],
    );
    let mammoth = kit::obj(&e, P0, index::WAR_MAMMOTH);
    let jace = kit::obj(&e, P1, index::JACE_BELEREN);
    kit::set_counters(&mut e, jace, CounterKind::Loyalty, 1);
    attack_walker(&mut e, mammoth, jace);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20);
}
