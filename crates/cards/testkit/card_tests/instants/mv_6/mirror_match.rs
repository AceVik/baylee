//! Mirror Match: each attacker is blocked by a copy of itself until the end
//! of combat.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1f0883f8-89c9-4620-9837-72a2909e0599")
}

/// "Cast this spell only during the declare blockers step. For each creature
/// attacking you or a planeswalker you control, create a token that's a copy of
/// that creature and that's blocking that creature. Exile those tokens at end of
/// combat."
#[test]
fn every_attacker_meets_its_own_copy() {
    let (giant, bears) = (index::HILL_GIANT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[giant, bears], &[], &[], &[card()]);
    let (giant, bears) = (kit::obj(&e, P0, giant), kit::obj(&e, P0, bears));
    kit::attackers_offered(&mut e);
    let attackers = [giant, bears].map(|a| (a, Defender::Player(P1))).to_vec();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::to_step(&mut e, P1, Step::DeclareBlockers);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 6)]);
    kit::cast_at(&mut e, P1, card(), &[], &[]);
    let copies = tokens_of(&e, P1);
    assert_eq!(copies.len(), 2);
    for attacker in [giant, bears] {
        let [copy] = e.state().combat.blockers_of(attacker)[..] else {
            panic!("one copy blocks it")
        };
        assert!(copies.contains(&copy));
        assert_eq!(pt(&e, copy), pt(&e, attacker));
    }
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20);
    assert_eq!(
        kit::zone_of(&e, giant),
        Zone::Graveyard,
        "3 damage from its copy"
    );
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert!(tokens_of(&e, P1).is_empty());
}

/// "Exile those tokens at end of combat": one that survives goes too.
#[test]
fn a_copy_that_survives_is_exiled_at_end_of_combat() {
    let wall = index::GIANT_SPIDER;
    let mut e = kit::game_now(SEED, &[wall], &[], &[], &[card()]);
    let spider = kit::obj(&e, P0, wall);
    kit::attackers_offered(&mut e);
    let attackers = vec![(spider, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::to_step(&mut e, P1, Step::DeclareBlockers);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 6)]);
    kit::cast_at(&mut e, P1, card(), &[], &[]);
    pass_until(&mut e, |e| e.state().turn.step == Step::CombatDamage);
    assert_eq!(tokens_of(&e, P1).len(), 1, "2 damage on a 2/4");
    kit::through_combat(&mut e);
    assert!(tokens_of(&e, P1).is_empty());
    assert_eq!(kit::zone_of(&e, spider), Zone::Battlefield);
}
