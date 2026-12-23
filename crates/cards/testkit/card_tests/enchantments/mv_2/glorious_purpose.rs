//! Glorious Purpose — {1}{U} — Enchantment — Plan
//! Six schemes and the plan is played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("182baad0-ec6e-4e93-9dfc-7c80b37005de")
}

/// The Grifter connives once with `plans` plan counters already there, and P0
/// casts everything it is offered.
fn connive(
    plans: u16,
    library: &[CardIndex],
) -> (Engine<RegistryLookup>, ObjectId, ObjectId, Vec<ObjectId>) {
    let grifter = index::HYPNOTIC_GRIFTER;
    let mut e = kit::game_now(SEED, &[card(), grifter], &[], library, &[]);
    let deck: Vec<_> = library
        .iter()
        .map(|c| kit::put_on_top(&mut e, P0, *c))
        .collect();
    let (plan, creature) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, grifter));
    if plans > 0 {
        kit::set_counters(&mut e, plan, baylee_cards_dsl::counters::PLAN, plans);
    }
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    activate(&mut e, P0, grifter, 0);
    drive(
        &mut e,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |e, pending| match pending {
            // The drawn card is the only one in hand.
            Pending::DiscardChoice { .. } => Some(PlayerAction::ChooseObjects {
                objects: e.state().zones.list(ZoneLocation::Hand(P0)).to_vec(),
            }),
            Pending::ChooseCards { options, .. } => Some(PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            }),
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![P1],
            }),
            _ => None,
        },
    );
    (e, plan, creature, deck)
}

/// "Whenever a creature you control connives, put a +1/+1 counter on that
/// creature and a plan counter on this enchantment." The land that was discarded
/// gave no counter of its own.
#[test]
fn a_scheme_strengthens_the_schemer_and_the_plan() {
    let (e, plan, creature, _) = connive(0, &[index::SWAMP]);
    assert_eq!(counters_on(&e, creature, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, plan, baylee_cards_dsl::counters::PLAN), 1);
    assert_eq!(kit::zone_of(&e, plan), Zone::Battlefield);
}

/// "When the sixth plan counter is put on this enchantment, sacrifice it. If you
/// do, exile the top four cards of your library. You may cast any number of
/// spells from among them without paying their mana costs. Put the rest into
/// your hand."
#[test]
fn the_sixth_scheme_plays_the_four_cards() {
    let (bears, bolt, swamp) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT, index::SWAMP);
    // The last one is on top and is the card the Grifter discards.
    let (e, plan, _, deck) = connive(5, &[swamp, bears, bolt, swamp, swamp]);
    assert_eq!(kit::zone_of(&e, plan), Zone::Graveyard);
    let zones: Vec<_> = deck.iter().map(|id| kit::zone_of(&e, *id)).collect();
    assert_eq!(
        zones,
        [
            Zone::Hand,
            Zone::Battlefield,
            Zone::Graveyard,
            Zone::Hand,
            Zone::Graveyard
        ]
    );
}
