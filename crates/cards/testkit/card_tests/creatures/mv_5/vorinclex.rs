//! Vorinclex // The Grand Evolution: digs up two creatures, grows them, and sends
//! them to fight.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("166e5680-b8cf-47da-bcae-3591367c5fb4")
}

/// The ability `source` was given, if any.
fn granted_to(e: &Engine<RegistryLookup>, source: ObjectId) -> Option<u32> {
    let Pending::Priority { legal, .. } = e.pending() else {
        return None;
    };
    legal
        .abilities
        .iter()
        .find(|&&(id, idx)| id == source && baylee_engine::choice::granted_slot(idx).is_some())
        .map(|(_, idx)| *idx)
}

/// "When Vorinclex enters, search your library for up to two Forest cards,
/// reveal them, put them into your hand, then shuffle."
#[test]
fn it_finds_two_forests() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, card());
    let (_, forests) = kit::card_choice(&mut e);
    kit::choose(&mut e, &forests[..2]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
    assert!(
        forests[..2]
            .iter()
            .all(|id| kit::zone_of(&e, *id) == Zone::Hand)
    );
}

/// I: "Mill ten cards. Put up to two creature cards from among the milled
/// cards onto the battlefield." II: "Distribute seven +1/+1 counters among any
/// number of target creatures you control." III: "Until end of turn, creatures
/// you control gain '{1}: This creature fights target creature you don't
/// control.'"
#[test]
fn the_saga_mills_two_creatures_grows_them_and_lets_them_fight() {
    let (bears, giant, wurm) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::CRAW_WURM);
    let hand = [bears, giant, bears];
    let mut e = kit::game_now(SEED, &[card()], &[wurm], &hand, &[]);
    let (saga, foe) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, wurm));
    let elsewhere = kit::into_graveyard(&mut e, P0, bears);
    let two = [bears, giant].map(|c| kit::put_on_top(&mut e, P0, c));
    let library = library_size(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 8)]);
    activate(&mut e, P0, card(), 1);
    let (_, mut offer) = kit::card_choice(&mut e);
    offer.sort_unstable();
    let mut milled = two.to_vec();
    milled.sort_unstable();
    assert_eq!(offer, milled, "not {elsewhere:?}, which lay there before");
    kit::choose(&mut e, &two);
    kit::settle(&mut e);
    assert_eq!(library_size(&e, P0), library - 10);
    assert_eq!(two.map(|id| kit::zone_of(&e, id)), [Zone::Battlefield; 2]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &two, &[]);
    assert!(matches!(e.pending(), Pending::ChooseNumber { .. }));
    e.apply(P0, PlayerAction::ChooseNumber(5)).unwrap();
    kit::settle(&mut e);
    let grown = two.map(|id| counters_on(&e, id, CounterKind::P1P1));
    assert_eq!(grown, [5, 2]);
    let (_, forests) = kit::card_choice(&mut e);
    kit::choose(&mut e, &forests[..2]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(saga).unwrap().face_index, 0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(granted_to(&e, saga).is_none(), "it came back afterwards");
    let ability_index = granted_to(&e, two[0]).expect("the Bears may fight");
    let source = two[0];
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert_eq!(options.as_slice(), [foe]);
    kit::aim(&mut e, &[foe], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, foe), Zone::Graveyard, "seven damage");
    assert_eq!(kit::damage_on(&e, source), 6);
}
