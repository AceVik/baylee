//! `cards/artifacts/equipment/mv_2/thieves_tools.rs`, played.
//!
//! Thieves' Tools ({1}{B} Equipment): "When this Equipment enters, create a
//! Treasure token. Equipped creature can't be blocked as long as its power is
//! 3 or less. Equip {2}"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::{HouseRules, RULES_REVISION};

fn thieves_tools() -> CardIndex {
    card_index("7fe361ef-a168-4847-92a2-21c1661aac06")
}

/// The Tools cast and equipped to p0's Hill Giant in p0's first main
/// phase, under rules revision `revision`, with a Gray Ogre across the table
/// and Giant Growth in hand. The "can't be blocked" changed with revision 1,
/// and a game below it plays as every record from before.
fn equipped_giant(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[hill_giant()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[thieves_tools(), giant_growth()])
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);
    let giant = lk::obj(&e, lk::P0, hill_giant());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P0, thieves_tools());
    lk::settle(&mut e);
    let tools = lk::obj(&e, lk::P0, thieves_tools());
    assert_eq!(
        tokens_of(&e, lk::P0).len(),
        1,
        "the Tools entered and made a Treasure"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    activate(&mut e, lk::P0, thieves_tools(), 0);
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    assert_eq!(
        e.state().object(tools).expect("the Tools").attached_to,
        Some(giant),
        "equipped to the Giant"
    );
    (e, giant)
}

/// The Giant grows to 6/6 with Giant Growth, a layer 7c effect.
fn pump(e: &mut Engine<RegistryLookup>, giant: ObjectId) {
    lk::float(e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(e, lk::P0, giant_growth(), &[giant], &[]);
    assert_eq!(pt(e, giant), (6, 6));
}

/// Whether the Ogre is offered as a blocker for the attacking Giant.
fn ogre_may_block(e: &mut Engine<RegistryLookup>, giant: ObjectId) -> bool {
    let ogre = lk::obj(e, lk::P1, gray_ogre());
    attack_and_collect_blocks(e, giant, lk::P1)
        .iter()
        .any(|b| b.blocker == ogre && b.attackers.contains(&giant))
}

/// A 3/3 wearing the Tools has power 3 or less: it can't be blocked.
#[test]
fn the_equipped_creature_with_power_3_or_less_cant_be_blocked() {
    let (mut e, giant) = equipped_giant(RULES_REVISION);
    assert!(!ogre_may_block(&mut e, giant), "the 3/3 can't be blocked");
}

/// Pumped to 6/6 it has power 4 or more and may be blocked. "Can't be
/// blocked" is a restriction read as blockers are declared (CR 509.1b),
/// against the creature as it stands then; read as a keyword granted in
/// layer 6, it saw the Giant's power before Giant Growth, 3, and left it
/// unblockable.
#[test]
fn a_pumped_creature_may_be_blocked() {
    let (mut e, giant) = equipped_giant(RULES_REVISION);
    pump(&mut e, giant);
    assert!(!keywords(&e, giant).contains(KeywordSet::UNBLOCKABLE));
    assert!(ogre_may_block(&mut e, giant), "the 6/6 may be blocked");
}

/// Below rules revision 1 (every record from before the fix) the Tools play
/// as they were played: the pumped 6/6 still can't be blocked.
#[test]
fn a_record_from_before_the_fix_plays_the_old_tools() {
    let (mut e, giant) = equipped_giant(0);
    pump(&mut e, giant);
    assert!(
        keywords(&e, giant).contains(KeywordSet::UNBLOCKABLE),
        "the old card grants the keyword"
    );
    assert!(
        !ogre_may_block(&mut e, giant),
        "revision 0 leaves the 6/6 unblockable"
    );
}
