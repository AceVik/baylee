//! Curse of the Werefox: a Monster Role, and then a fight.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("64b41b54-ca22-41df-8bd3-dc4f7832fbb7")
}

/// My Grizzly Bears against their Gray Ogre and Hill Giant: casts it on the
/// Bears and stops where the foe is asked for.
fn werefox() -> (Engine<RegistryLookup>, ObjectId, [ObjectId; 2]) {
    let (bears, ogre, giant) = (index::GRIZZLY_BEARS, index::GRAY_OGRE, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears], &[ogre, giant], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    let theirs = [ogre, giant].map(|foe| kit::obj(&e, P1, foe));
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P0, card());
    assert_eq!(aim_at(&mut e, P0, mine), [mine], "a creature you control");
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(pt(&e, mine), (3, 3), "the Role is on it already");
    assert!(keywords_of(&e, mine).contains(KeywordSet::TRAMPLE));
    (e, mine, theirs)
}

/// "When you do, that creature fights up to one target creature you don't
/// control."
#[test]
fn it_fights_as_a_three_three() {
    let (mut e, mine, [ogre, giant]) = werefox();
    let Pending::ChooseTargets { options, min, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!((options.len(), *min), (2, 0), "up to one of theirs");
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, mine), 2);
    assert_eq!(kit::damage_on(&e, giant), 0);
    assert_eq!(tokens_of(&e, P0).len(), 1, "the Role stays");
}

#[test]
fn it_need_not_fight() {
    let (mut e, mine, _) = werefox();
    kit::aim(&mut e, &[], &[]);
    kit::settle(&mut e);
    assert_eq!((pt(&e, mine), kit::damage_on(&e, mine)), ((3, 3), 0));
}
