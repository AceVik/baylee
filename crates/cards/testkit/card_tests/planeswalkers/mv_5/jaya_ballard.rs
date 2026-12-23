//! Jaya Ballard: mana for spells, a new hand, and an emblem that casts them
//! again.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a56c5ca5-70eb-4d5f-8116-2acbe5f5a3cb")
}

/// Casts Jaya off her own mana and sets her loyalty.
fn summon(e: &mut Engine<RegistryLookup>, loyalty: u16) -> ObjectId {
    kit::float(e, P0, &[(ManaColor::Red, 5)]);
    kit::cast_at(e, P0, card(), &[], &[]);
    let jaya = kit::obj(e, P0, card());
    assert_eq!(
        e.state()
            .object(jaya)
            .unwrap()
            .counters
            .get(CounterKind::Loyalty),
        5
    );
    kit::set_counters(e, jaya, CounterKind::Loyalty, loyalty);
    jaya
}

/// "+1: Add {R}{R}{R}. Spend this mana only to cast instant or sorcery spells."
#[test]
fn her_mana_casts_a_sorcery_and_no_creature() {
    let (giant, spell) = (index::GRAY_OGRE, index::MOLTEN_RAIN);
    let mut e = kit::game_now(SEED, &[], &[mountain()], &[card(), giant, spell], &[]);
    let land = kit::obj(&e, P1, mountain());
    summon(&mut e, 5);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(kit::pool_total(&e, P0), 3);
    assert!(!kit::castable(&e, P0, giant), "a creature spell");
    kit::cast_at(&mut e, P0, spell, &[land], &[]);
    assert_eq!(kit::zone_of(&e, land), Zone::Graveyard);
    assert_eq!(kit::pool_total(&e, P0), 0);
}

/// "+1: Discard up to three cards, then draw that many cards."
#[test]
fn she_discards_up_to_three_and_draws_as_many() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bears, bears, bears, bears], &[]);
    summon(&mut e, 5);
    activate(&mut e, P0, card(), 1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("a discard was expected: {:?}", e.pending());
    };
    assert_eq!((options.len(), min, max), (4, 0, 3));
    kit::choose(&mut e, &options[..2]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 4);
    assert_eq!(e.state().zones.list(ZoneLocation::Graveyard(P0)).len(), 2);
}

/// Whether P0 may cast the card right now, wherever it is.
fn may_cast(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { player: P0, legal } if legal.castable.contains(&card))
}

/// The emblem: instants and sorceries of your graveyard are cast for their
/// costs and exiled afterwards; one cast from the hand is not.
#[test]
fn her_emblem_casts_spells_from_the_graveyard_and_exiles_them() {
    let (shock, bears) = (index::SHOCK, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), shock, bears], &[shock]);
    let creature = kit::into_graveyard(&mut e, P0, bears);
    let theirs = kit::into_graveyard(&mut e, P1, shock);
    let jaya = summon(&mut e, 8);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert_eq!(kit::zone_of(&e, jaya), Zone::Graveyard);

    let spell = in_hand(&e, P0, shock).unwrap();
    for (life, zone) in [(18, Zone::Graveyard), (16, Zone::Exile)] {
        assert!(!may_cast(&e, spell), "it is not free");
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        assert!(may_cast(&e, spell));
        e.apply(P0, PlayerAction::CastSpell { card: spell })
            .unwrap();
        kit::aim(&mut e, &[], &[P1]);
        kit::settle(&mut e);
        assert_eq!((kit::life(&e, P1), kit::zone_of(&e, spell)), (life, zone));
    }
    kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::Green, 2)]);
    assert!(!may_cast(&e, theirs), "not from the opponent's graveyard");
    assert!(!may_cast(&e, creature), "no creature card");
    assert!(!may_cast(&e, spell), "nor from exile");
}
