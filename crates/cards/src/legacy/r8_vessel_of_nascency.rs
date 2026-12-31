//! Vessel of Nascency before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static DIG1: Filter = Filter::Or(&[
    Filter::ARTIFACT,
    Filter::CREATURE,
    Filter::ENCHANTMENT,
    Filter::LAND,
    Filter::PLANESWALKER,
]);

card!(
    index = index::VESSEL_OF_NASCENCY,
    oracle_id = "e33dec01-c114-436a-befc-dab4e806c10b",
    scryfall_id = "9d502ecf-b3a5-4657-8718-104e8f0ab9af",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Vessel of Nascency",
        mana_cost = mana!("{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!("{1}{G}", SacrificeSelf),
        &[Effect::PeekAndReveal {
            library: PlayerRel::You,
            count: Amount::Fixed(4),
            reveal_all: true,
            reveal_chosen: false,
            filter: &DIG1,
            min_pick: 1,
            max_pick: 1,
            picked: PeekPickDest::Hand,
            rest: PeekRestDest::Graveyard,
            if_picked: &[]
        }]
    ),],
);
