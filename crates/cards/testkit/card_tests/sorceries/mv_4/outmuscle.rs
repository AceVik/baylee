//! Outmuscle: the counter comes before the fight, and three green mana make
//! the fighter indestructible.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("185d84f4-6095-46ef-917f-3d662a86aa81")
}

/// Casts it off `green` green and the rest red mana, my Grizzly Bears against
/// their Hill Giant; returns the two.
#[track_caller]
fn outmuscle(green: u32) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears], &[giant], &[card()], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, giant));
    let mana = [(ManaColor::Green, green), (ManaColor::Red, 4 - green)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("the fighter is a target: {:?}", e.pending());
    };
    assert_eq!(options.as_slice(), &[mine], "a creature you control");
    kit::aim(&mut e, &[mine], &[]);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("so is its foe: {:?}", e.pending());
    };
    assert_eq!(
        options.as_slice(),
        &[theirs],
        "a creature you don't control"
    );
    kit::aim(&mut e, &[theirs], &[]);
    kit::settle(&mut e);
    (e, mine, theirs)
}

/// "Put a +1/+1 counter on target creature you control, then it fights target
/// creature you don't control." The 2/2 deals three damage and is dealt three;
/// two green mana are one short of adamant.
#[test]
fn the_counter_counts_in_the_fight() {
    let (e, mine, theirs) = outmuscle(2);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard, "3 damage");
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard, "a 3/3 dealt 3");
}

/// "Adamant — If at least three green mana was spent to cast this spell, the
/// creature you control gains indestructible until end of turn."
#[test]
fn three_green_mana_make_the_fighter_indestructible() {
    let (mut e, mine, theirs) = outmuscle(3);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    assert_eq!((pt(&e, mine), kit::damage_on(&e, mine)), ((3, 3), 3));
    assert!(keywords_of(&e, mine).contains(KeywordSet::INDESTRUCTIBLE));
    kit::next_main(&mut e, P0);
    assert!(!keywords_of(&e, mine).contains(KeywordSet::INDESTRUCTIBLE));
}
