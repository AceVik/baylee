//! Septic Rats — {1}{B}{B} — Creature — Phyrexian Rat
//! Oracle: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
//! Oracle: Whenever this creature attacks, if defending player is poisoned, it gets +1/+1 until end of turn.
//! Set: MBS #55 — Mirrodin Besieged | Scryfall ID: 8e7915d9-b941-4675-9a1b-18e579977144 | Oracle ID: c7335845-ace9-402d-a5be-3bfe3fe9b089
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "If defending player is poisoned" (CR 122.1f): one or more poison counters.
const POISONED: DefenderIs = DefenderIs::Compared {
    what: PlayerMeasure::Counters(CounterKind::Poison),
    op: AmountCmp::AtLeast,
    with: ComparedWith::Number(1),
};

card!(
    index = index::SEPTIC_RATS,
    oracle_id = "c7335845-ace9-402d-a5be-3bfe3fe9b089",
    scryfall_id = "8e7915d9-b941-4675-9a1b-18e579977144",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::INFECT,
    faces = &[face!(
        name = "Septic Rats",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::RAT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::PumpFilter {
            filter: &Filter::This,
            controlled_by: None,
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        }],
        condition = Some(Condition::PlayerIs(PlayerRel::DefendingPlayer, POISONED))
    ),],
);
