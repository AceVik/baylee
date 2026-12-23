//! Evershrike: it returns with an Aura of the hand on it, or is exiled.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9f148f1f-53c5-477d-ba91-a2415db65adf")
}

/// Evershrike in the graveyard, Holy Strength in hand, its ability activated
/// for an X of `x`; returns both and what the hand offered.
fn returned(x: u32) -> (Engine<RegistryLookup>, ObjectId, ObjectId, Vec<ObjectId>) {
    let aura = index::HOLY_STRENGTH;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), aura], &[]);
    let shrike = kit::into_graveyard(&mut e, P0, card());
    let strength = in_hand(&e, P0, aura).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 2 + x)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: shrike,
            ability_index: 2,
        },
    )
    .unwrap();
    if let Pending::ChooseNumber { player, .. } = e.pending().clone() {
        e.apply(player, PlayerAction::ChooseNumber(x)).unwrap();
    }
    let offered = std::cell::RefCell::new(Vec::new());
    pass_until(&mut e, |e| match e.pending() {
        Pending::ChooseCards { options, .. } => {
            offered.borrow_mut().clone_from(options);
            true
        }
        _ => stack_is_empty(e),
    });
    (e, shrike, strength, offered.into_inner())
}

/// "{X}{W/B}{W/B}: Return this card from your graveyard to the battlefield.
/// You may put an Aura card with mana value X or less from your hand onto the
/// battlefield attached to it. If you don't, exile this creature."
#[test]
fn it_returns_with_the_aura_and_gets_two_for_it() {
    let (mut e, shrike, strength, offered) = returned(1);
    assert_eq!(offered, [strength]);
    kit::choose(&mut e, &[strength]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, shrike), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, strength), Zone::Battlefield);
    assert_eq!(
        pt(&e, shrike),
        (2 + 2 + 1, 2 + 2 + 2),
        "+2/+2 for the Aura, +1/+2 by it"
    );
}

#[test]
fn without_an_aura_it_is_exiled() {
    let (mut e, shrike, strength, _) = returned(1);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, shrike), Zone::Exile);
    assert_eq!(kit::zone_of(&e, strength), Zone::Hand);

    let (mut e, shrike, _, offered) = returned(0);
    assert!(offered.is_empty(), "Holy Strength costs more than nought");
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, shrike), Zone::Exile);
}
