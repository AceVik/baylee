//! Back for More: up from the grave and into a fight.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("670df8be-21cd-49d8-92e3-d7cc38b256d6")
}

/// Craw Wurm returns from my graveyard, and the foe is asked for.
fn back() -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (wurm, giant, bears) = (index::CRAW_WURM, index::HILL_GIANT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[bears], &[giant], &[card(), wurm], &[]);
    let wurm = kit::into_graveyard(&mut e, P0, wurm);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    aim_at(&mut e, P0, wurm);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let giant = kit::obj(&e, P1, giant);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Battlefield, "first of all");
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending()
    else {
        unreachable!()
    };
    assert_eq!((options.as_slice(), *min, *max), (&[giant][..], 0, 1));
    (e, wurm, giant)
}

/// "When you do, it fights up to one target creature you don't control."
#[test]
fn the_returned_creature_fights() {
    let (mut e, wurm, giant) = back();
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, wurm), 3);
}

#[test]
fn it_may_come_back_in_peace() {
    let (mut e, wurm, giant) = back();
    kit::aim(&mut e, &[], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::damage_on(&e, wurm), 0);
    assert_eq!(kit::damage_on(&e, giant), 0);
}
