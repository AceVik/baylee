//! Costs paid with a card of the graveyard, the hand or the library, and the
//! alternative cost "you may have each other player gain life".

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

fn list(e: &Game, zone: ZoneLocation) -> Vec<ObjectId> {
    e.state().zones.list(zone).clone()
}

/// Anurid Scavenger (ODY #228): "Protection from black. At the beginning of
/// your upkeep, sacrifice this creature unless you put a card from your
/// graveyard on the bottom of your library."
#[test]
fn anurid_scavenger_lives_off_the_graveyard() {
    let card = index::ANURID_SCAVENGER;
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(SEED, &[], &[], &[card, bolt], &[index::TERROR]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P0, card);
    lk::settle(&mut e);
    let scavenger = lk::obj(&e, P0, card);
    let food = lk::into_graveyard(&mut e, P0, bolt);
    lk::pass_once(&mut e);
    lk::float(&mut e, P1, &[(ManaColor::Black, 2)]);
    assert!(
        !lk::castable(&e, P1, index::TERROR),
        "a black spell's only creature"
    );
    pass_until(&mut e, |e| lk::in_own_main(e, P1));
    lk::walk_paying(&mut e, |e| lk::in_own_main(e, P0));
    assert_eq!(lk::zone_of(&e, scavenger), Zone::Battlefield);
    let library = list(&e, ZoneLocation::Library(P0));
    assert_eq!(library.first(), Some(&food), "at the bottom");
    lk::walk_paying(&mut e, |e| lk::in_own_main(e, P1));
    lk::walk_paying(&mut e, |e| lk::in_own_main(e, P0));
    assert_eq!(
        lk::zone_of(&e, scavenger),
        Zone::Graveyard,
        "nothing to pay"
    );
}

/// Battlefield Scrounger (ODY #229): "Threshold — Put three cards from your
/// graveyard on the bottom of your library: This creature gets +3/+3 until end
/// of turn. Activate only once each turn and only if there are seven or more
/// cards in your graveyard."
#[test]
fn battlefield_scrounger_eats_three_cards_once_a_turn() {
    let card = index::BATTLEFIELD_SCROUNGER;
    let mut e = lk::game_now(SEED, &[card], &[], &[], &[]);
    let scrounger = lk::obj(&e, P0, card);
    seed_graveyard(&mut e, P0, 6);
    assert!(!lk::offered(&e, card, P0, 0), "six are no threshold");
    seed_graveyard(&mut e, P0, 4);
    let food = list(&e, ZoneLocation::Graveyard(P0));
    activate(&mut e, P0, card, 0);
    lk::resolve_with(&mut e, &food);
    assert_eq!(pt(&e, scrounger), (6, 6));
    assert_eq!(list(&e, ZoneLocation::Graveyard(P0)).len(), 7);
    assert!(!lk::offered(&e, card, P0, 0), "once each turn");
    lk::next_main(&mut e, P0);
    assert_eq!(pt(&e, scrounger), (3, 3));
    assert!(lk::offered(&e, card, P0, 0));
    assert!(lk::offers_no_ability_at(5, card), "it was a stub");
}

/// Hidden Retreat (STH #7): "Put a card from your hand on top of your library:
/// Prevent all damage that would be dealt by target instant or sorcery spell
/// this turn."
#[test]
fn hidden_retreat_stops_a_bolt_for_a_card() {
    let card = index::HIDDEN_RETREAT;
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(SEED, &[card], &[], &[index::GRIZZLY_BEARS], &[bolt]);
    let bears = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
    assert!(!lk::offered(&e, card, P0, 0), "no spell to aim at");
    lk::pass_once(&mut e);
    lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    let spell = in_hand(&e, P1, bolt).unwrap();
    cast_with_floating(&mut e, P1, bolt);
    lk::aim(&mut e, &[], &[P0]);
    lk::pass_once(&mut e);
    activate(&mut e, P0, card, 0);
    for _ in 0..2 {
        match e.pending() {
            Pending::ChooseTargets { .. } => lk::aim(&mut e, &[spell], &[]),
            Pending::ChooseCards { .. } => lk::choose(&mut e, &[bears]),
            _ => {}
        }
    }
    assert_eq!(lk::top_of(&e, P0, 1), [bears], "paid at once");
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, spell), Zone::Graveyard);
    assert_eq!(lk::life(&e, P0), 20);
}

/// Millikin (ODY #303): "{T}, Mill a card: Add {C}. (Activate only as an
/// instant.)" A cost that moves a card of the library leaves it no mana ability
/// (CR 605.1a), so it goes on the stack.
#[test]
fn millikin_mills_for_mana() {
    let card = index::MILLIKIN;
    let mut e = lk::game_now(SEED, &[card], &[], &[], &[]);
    let millikin = lk::obj(&e, P0, card);
    let top = lk::top_of(&e, P0, 1)[0];
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    let action = if legal.mana_abilities.contains(&millikin) {
        PlayerAction::ActivateManaAbility { source: millikin }
    } else {
        PlayerAction::ActivateAbility {
            source: millikin,
            ability_index: 0,
        }
    };
    e.apply(P0, action).expect("the ability is offered");
    assert!(!stack_is_empty(&e), "no mana ability");
    assert!(lk::tapped(&e, millikin));
    assert_eq!(lk::zone_of(&e, top), Zone::Graveyard, "paid at once");
    lk::settle(&mut e);
    assert_eq!(lk::pool_of(&e, P0, ManaColor::Colorless), 1);
}

/// Casts `card` for player 0 without any mana, if it is offered.
#[track_caller]
fn cast_for_free(e: &mut Game, card: CardIndex) -> bool {
    if !lk::castable(e, P0, card) {
        return false;
    }
    cast_with_floating(e, P0, card);
    lk::resolve_with(e, &[]);
    true
}

/// Reverent Silence (NEM #111) and Skyshroud Cutter (NEM #114): "If you control
/// a Forest, rather than pay this spell's mana cost, you may have each other
/// player gain 6 life", and 5. The Silence destroys all enchantments. Below
/// rules revision 6 only the mana cost was there.
#[test]
fn the_others_gain_life_for_a_spell_of_the_forest() {
    for (card, gained) in [(index::REVERENT_SILENCE, 6), (index::SKYSHROUD_CUTTER, 5)] {
        for (revision, land) in [
            (baylee_core::preset::RULES_REVISION, forest()),
            (baylee_core::preset::RULES_REVISION, plains()),
            (5, forest()),
        ] {
            let anthem = [index::GLORIOUS_ANTHEM];
            let mut e = lk::game_at(revision, SEED, &[land], &anthem, &[card], &[]);
            let played = in_hand(&e, P0, card).unwrap();
            let anthem = lk::obj(&e, P1, index::GLORIOUS_ANTHEM);
            let cast = cast_for_free(&mut e, card);
            assert_eq!(cast, revision > 5 && land == forest());
            assert_eq!(lk::life(&e, P1), if cast { 20 + gained } else { 20 });
            assert_eq!(lk::life(&e, P0), 20);
            let silenced = cast && card == index::REVERENT_SILENCE;
            let home = |gone| {
                if gone {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            };
            assert_eq!(lk::zone_of(&e, anthem), home(silenced));
            if cast {
                assert_eq!(lk::zone_of(&e, played), home(silenced));
            }
        }
    }
}
