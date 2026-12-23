//! Urborg Lhurgoyf — {1}{G} — Creature — Lhurgoyf
//! Oracle: Kicker {U} and/or {B} (You may pay an additional {U} and/or {B} as you cast this spell.)
//! Oracle: As this creature enters, mill three cards for each time it was kicked.
//! Oracle: Urborg Lhurgoyf's power is equal to the number of creature cards in your graveyard and its toughness is equal to that number plus 1.
//! Set: DMU #186 — Dominaria United | Scryfall ID: a6f97236-1497-4811-8189-0545707451da | Oracle ID: f84d8217-51a4-49ba-9df6-d080ed38f37d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::URBORG_LHURGOYF,
    oracle_id = "f84d8217-51a4-49ba-9df6-d080ed38f37d",
    scryfall_id = "a6f97236-1497-4811-8189-0545707451da",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(name = "Urborg Lhurgoyf",
mana_cost = mana!("{1}{G}"),
types = TypeSet::CREATURE,
subtypes = &[subtypes::creature::LHURGOYF],
power = Some(0),
toughness = Some(1+*),),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::CharacteristicPT {
            count: PtCount::InGraveyards {
                who: PlayerRel::You,
                filter: &Filter::CREATURE
            },
            toughness_plus: 1,
        }
    ),],
);
