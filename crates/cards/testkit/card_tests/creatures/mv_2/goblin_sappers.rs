//! `cards/creatures/mv_2/goblin_sappers.rs`, played.
//!
//! Oracle:
//! - "{R}{R}, {T}: Target creature you control can't be blocked this turn. Destroy it and this creature at end of combat."
//! - "{R}{R}{R}{R}, {T}: Target creature you control can't be blocked this turn. Destroy it at end of combat."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn goblin_sappers() -> CardIndex {
    card_index("9e095761-cdae-4ab2-b2d3-099b0b39600a")
}

#[test]
fn the_samurai_exiles_the_sappers_at_end_of_combat() {
    use baylee_core::preset::RULES_REVISION;
    let samurai = index::SAMURAI_OF_THE_PALE_CURTAIN;
    for (revision, zone) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Exile)] {
        let mut e = lk::game_at(revision, SEED, &[samurai, goblin_sappers()], &[], &[], &[]);
        let attacker = lk::obj(&e, P0, samurai);
        let sappers = lk::obj(&e, P0, goblin_sappers());
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        lk::use_ability(&mut e, P0, goblin_sappers(), 0, &[attacker], &[]);
        lk::attack(&mut e, &[attacker]);
        lk::through_combat(&mut e);
        assert_eq!(lk::zone_of(&e, attacker), Zone::Exile);
        assert_eq!(lk::zone_of(&e, sappers), zone);
    }
}

/// Activates `ability` of Goblin Sappers at player 0's Grizzly Bears, with a
/// Hill Giant on the other side that could block the Bears and is no target,
/// then attacks with the Bears and plays the combat out.
fn sap_and_attack(ability: u32, red: u32) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut engine = lk::game(
        SEED,
        &[goblin_sappers(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let sappers = lk::obj(&engine, P0, goblin_sappers());
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    lk::float(&mut engine, P0, &[(ManaColor::Red, red)]);
    activate(&mut engine, P0, goblin_sappers(), ability);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected a target choice, got {:?}", engine.pending());
    };
    assert!(
        options.contains(&bears),
        "a creature you control is a target"
    );
    assert!(
        !options.contains(&giant),
        "an opponent's creature is not a target: \"target creature you control\""
    );
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);
    assert_eq!(
        lk::zone_of(&engine, bears),
        Zone::Battlefield,
        "nothing is destroyed before end of combat"
    );

    let offer = lk::attack(&mut engine, &[bears]);
    assert!(
        !lk::may_block(&offer, giant, bears),
        "the target can't be blocked this turn"
    );
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    (engine, sappers, bears)
}

#[test]
fn goblin_sappers_cheap_ability_destroys_both_at_end_of_combat() {
    let (engine, sappers, bears) = sap_and_attack(0, 2);
    assert_eq!(lk::life(&engine, P1), 18, "the unblockable Bears connected");
    assert_eq!(lk::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, sappers), Zone::Graveyard);
}

#[test]
fn goblin_sappers_expensive_ability_destroys_only_the_target() {
    let (engine, sappers, bears) = sap_and_attack(1, 4);
    assert_eq!(lk::life(&engine, P1), 18, "the unblockable Bears connected");
    assert_eq!(lk::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, sappers), Zone::Battlefield);
}
