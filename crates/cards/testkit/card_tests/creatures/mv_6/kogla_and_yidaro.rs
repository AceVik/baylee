//! Kogla and Yidaro: arrives fighting or charging, and from the hand breaks an
//! artifact and goes home.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fe8c2b7e-f80d-4acb-a976-edcf436a78a9")
}

/// Casts it and chooses the mode of its arrival.
#[track_caller]
fn arrive(theirs: CardIndex, mode: usize) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[], &[theirs], &[card()], &[]);
    let foe = kit::obj(&e, P1, theirs);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    let mode = usize::try_from(options[mode].index).unwrap();
    e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
    (e, foe)
}

/// "It gains trample and haste until end of turn."
#[test]
fn it_arrives_charging() {
    let (mut e, _) = arrive(index::HILL_GIANT, 0);
    kit::settle(&mut e);
    let both = KeywordSet::TRAMPLE.union(KeywordSet::HASTE);
    let kogla = kit::obj(&e, P0, card());
    assert!(keywords(&e, kogla).contains(both));
    assert!(kit::attackers_offered(&mut e).contains(&kogla));
}

/// "It fights target creature you don't control."
#[test]
fn it_arrives_fighting() {
    let (mut e, giant) = arrive(index::HILL_GIANT, 1);
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    let kogla = kit::obj(&e, P0, card());
    assert_eq!(kit::damage_on(&e, kogla), 3);
    assert!(!keywords(&e, kogla).contains(KeywordSet::HASTE));
}

/// "{2}{R}{G}, Discard this card: Destroy up to one target artifact or
/// enchantment. Shuffle this card into your library from your graveyard, then
/// draw a card." With no target the rest still happens.
#[test]
fn from_the_hand_it_breaks_an_artifact_and_is_shuffled_away() {
    for aimed in [true, false] {
        let relic = index::SOL_RING;
        let mut e = kit::game_now(SEED, &[], &[relic], &[card()], &[]);
        let (kogla, ring) = (in_hand(&e, P0, card()).unwrap(), kit::obj(&e, P1, relic));
        let library = library_size(&e, P0);
        kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::Green, 2)]);
        activate(&mut e, P0, card(), 1);
        assert_eq!(kit::zone_of(&e, kogla), Zone::Graveyard, "a cost");
        let target: &[ObjectId] = if aimed {
            std::slice::from_ref(&ring)
        } else {
            &[]
        };
        kit::aim(&mut e, target, &[]);
        kit::settle(&mut e);
        let stands = kit::zone_of(&e, ring) == Zone::Battlefield;
        assert_eq!(stands, !aimed);
        assert_ne!(kit::zone_of(&e, kogla), Zone::Graveyard);
        assert_eq!(library_size(&e, P0), library, "one in, one out");
        assert_eq!(kit::cards_in_hand(&e, P0), 1);
    }
}
