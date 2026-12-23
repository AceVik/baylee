//! The Licids: "This creature loses this ability and becomes an Aura
//! enchantment with enchant creature. Attach it to target creature. You may
//! pay [cost] to end this effect." What an Aura does for its creature is each
//! card's own test.

use super::legends_kit as lk;
#[allow(clippy::wildcard_imports)] // the card tests' own vocabulary
use super::*;
use baylee_engine::choice::GrantedActionKind;

/// One mana of each colour named, for a cost.
pub type Mana<'a> = &'a [(ManaColor, u32)];

/// The special action that ends the effect on `licid`, when it is offered to
/// the player holding priority.
pub fn end_offer(
    e: &Engine<RegistryLookup>,
    licid: ObjectId,
) -> Option<baylee_core::ids::GrantedActionId> {
    let Pending::Priority { legal, .. } = e.pending() else {
        return None;
    };
    legal
        .granted_actions
        .iter()
        .find(|g| {
            matches!(g.effect, GrantedActionKind::EndContinuousEffects { target }
                if target.object == licid)
        })
        .map(|g| g.id)
}

/// Pays `cost` for player 0's `card`, aims it at `host`, and checks that it
/// is now an Aura on that creature and no creature.
#[track_caller]
pub fn enchant(
    e: &mut Engine<RegistryLookup>,
    card: CardIndex,
    cost: Mana,
    host: ObjectId,
) -> ObjectId {
    let licid = lk::obj(e, lk::P0, card);
    assert!(!lk::offered(e, card, lk::P0, 0), "the cost has mana in it");
    lk::float(e, lk::P0, cost);
    activate(e, lk::P0, card, 0);
    lk::aim(e, &[host], &[]);
    assert!(lk::tapped(e, licid), "{{T}} is part of the cost");
    assert_eq!(lk::pool_total(e, lk::P0), 0, "the whole cost was paid");
    lk::settle(e);
    let object = e.state().object(licid).unwrap();
    assert_eq!(object.attached_to, Some(host));
    let types = object.characteristics().types;
    assert!(types.contains(TypeSet::ENCHANTMENT) && !types.contains(TypeSet::CREATURE));
    licid
}

/// Plays the shared sentences on `card` around its enchanted creature: the
/// Licid enchants player `host_seat`'s Gray Ogre, has lost the ability on a
/// turn that finds it untapped, and is a creature with the ability again once
/// `end` was paid. `check` is told each time whether the Ogre is enchanted.
#[track_caller]
pub fn lifecycle(
    card: CardIndex,
    cost: Mana,
    end: Mana,
    host_seat: PlayerId,
    check: impl Fn(&Engine<RegistryLookup>, ObjectId, bool),
) {
    let boards: [&[CardIndex]; 2] = if host_seat == lk::P0 {
        [&[card, gray_ogre()], &[]]
    } else {
        [&[card], &[gray_ogre()]]
    };
    let mut e = lk::game_now(SEED, boards[0], boards[1], &[], &[]);
    let host = lk::obj(&e, host_seat, gray_ogre());
    check(&e, host, false);
    let licid = enchant(&mut e, card, cost, host);
    check(&e, host, true);
    assert_eq!(end_offer(&e, licid), None, "ending it costs mana");

    // Untapped again a turn later, the Aura still has no ability to press.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert!(!lk::tapped(&e, licid));
    check(&e, host, true);
    lk::float(&mut e, lk::P0, cost);
    assert!(!lk::offered(&e, card, lk::P0, 0), "it loses this ability");

    // Paying ends the effect: a creature again, unattached, still there.
    lk::float(&mut e, lk::P0, end);
    let before = lk::pool_total(&e, lk::P0);
    let action = end_offer(&e, licid).expect("the effect may be ended");
    e.apply(lk::P0, PlayerAction::TakeGrantedAction { id: action })
        .expect("the offered action");
    let paid: u32 = end.iter().map(|(_, n)| n).sum();
    assert_eq!(lk::pool_total(&e, lk::P0), before - u64::from(paid));
    let object = e.state().object(licid).unwrap();
    assert_eq!((object.zone, object.attached_to), (Zone::Battlefield, None));
    let types = object.characteristics().types;
    assert!(types.contains(TypeSet::CREATURE) && !types.contains(TypeSet::ENCHANTMENT));
    check(&e, host, false);
    assert_eq!(end_offer(&e, licid), None, "nothing is left to end");
    lk::float(&mut e, lk::P0, cost);
    assert!(lk::offered(&e, card, lk::P0, 0), "it has the ability again");
}
