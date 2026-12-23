//! Deadeye Navigator: while it is paired, each creature of the pair can leave
//! and come straight back as a new object.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ebef6d84-b724-4a84-bcde-8eb6dc06717d")
}

/// The activated ability the pair gave this creature, if it is offered.
fn granted(e: &Engine<RegistryLookup>, creature: ObjectId) -> Option<PlayerAction> {
    let offer = priority_offer(e);
    let ability = offer.abilities.iter().find(|(id, _)| *id == creature)?;
    Some(PlayerAction::ActivateAbility {
        source: creature,
        ability_index: ability.1,
    })
}

/// "As long as Deadeye Navigator is paired with another creature, each of
/// those creatures has '{1}{U}: Exile this creature, then return it to the
/// battlefield under your control.'"
#[test]
fn the_partner_blinks_and_the_pair_is_over() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let partner = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
    cast_with_floating(&mut e, P0, card());
    assert_eq!(kit::card_choice(&mut e), (P0, vec![partner]));
    assert!(granted(&e, partner).is_none());
    kit::choose(&mut e, &[partner]);
    kit::settle(&mut e);
    let navigator = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    assert!(granted(&e, navigator).is_some(), "each of those creatures");
    let before = identity(&e, partner);
    let blink = granted(&e, partner).expect("the partner has it too");
    e.apply(P0, blink).unwrap();
    pass_until(&mut e, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(kit::zone_of(&e, partner), Zone::Battlefield);
    assert_ne!(identity(&e, partner), before, "a new object");
    // The Navigator may pair with the creature that came back; it does not.
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert!(granted(&e, navigator).is_none(), "no pair, no ability");
}
