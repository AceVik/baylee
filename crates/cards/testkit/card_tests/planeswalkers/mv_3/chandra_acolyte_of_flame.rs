//! Chandra, Acolyte of Flame: counters for the red planeswalkers, two Elementals
//! for a turn, and a small spell from the graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("626e8acc-20da-496c-9a79-bfbf7529c01d")
}

/// Casts a planeswalker for `mana` and returns it: a board can't deal one with
/// its loyalty.
fn summon(e: &mut Engine<RegistryLookup>, card: CardIndex, mana: &[(ManaColor, u32)]) -> ObjectId {
    kit::float(e, P0, mana);
    kit::cast_at(e, P0, card, &[], &[]);
    kit::obj(e, P0, card)
}

fn loyalty(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state()
        .object(id)
        .unwrap()
        .counters
        .get(CounterKind::Loyalty)
}

/// "0: Put a loyalty counter on each red planeswalker you control": herself and
/// another red one, not a blue one.
#[test]
fn each_red_planeswalker_gets_a_loyalty_counter() {
    let (novice, jace) = (index::CHANDRA_NOVICE_PYROMANCER, index::JACE_BELEREN);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), novice, jace], &[]);
    let novice = summon(&mut e, novice, &[(ManaColor::Red, 4)]);
    let jace = summon(&mut e, jace, &[(ManaColor::Blue, 3)]);
    let chandra = summon(&mut e, card(), &[(ManaColor::Red, 3)]);
    let before = [novice, jace, chandra].map(|id| loyalty(&e, id));
    assert_eq!(before, [5, 3, 4]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    let after = [novice, jace, chandra].map(|id| loyalty(&e, id));
    assert_eq!(after, [6, 3, 5]);
}

/// "0: Create two 1/1 red Elemental creature tokens. They gain haste. Sacrifice
/// them at the beginning of the next end step."
#[test]
fn two_hasty_elementals_last_until_the_end_step() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let chandra = summon(&mut e, card(), &[(ManaColor::Red, 3)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(loyalty(&e, chandra), 4, "it costs nothing");
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 2);
    kit::attack(&mut e, &tokens);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18, "both attacked the turn they came");
    assert_eq!(tokens_of(&e, P0).len(), 2);
    reach_their_main_phase(&mut e, P1);
    assert!(tokens_of(&e, P0).is_empty(), "sacrificed at the end step");
}

/// "−2: You may cast target instant or sorcery card with mana value 3 or less
/// from your graveyard": it is paid for, and exiled instead of coming back.
#[test]
fn a_small_spell_is_cast_from_the_graveyard_and_exiled() {
    let (shock, axe, bears) = (index::SHOCK, index::LAVA_AXE, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), shock, axe, bears], &[shock]);
    let spell = kit::into_graveyard(&mut e, P0, shock);
    for (seat, dead) in [(P0, axe), (P0, bears), (P1, shock)] {
        kit::into_graveyard(&mut e, seat, dead);
    }
    let chandra = summon(&mut e, card(), &[(ManaColor::Red, 3)]);
    activate(&mut e, P0, card(), 2);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected: {:?}", e.pending());
    };
    assert_eq!(
        options,
        [spell],
        "no big spell, no creature, no other graveyard"
    );
    kit::aim(&mut e, &[spell], &[]);
    assert_eq!(loyalty(&e, chandra), 2);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![spell]));
    kit::choose(&mut e, &[spell]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::pool_total(&e, P0), 0, "its mana cost was paid");
    assert_eq!(kit::life(&e, P1), 18);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
}
