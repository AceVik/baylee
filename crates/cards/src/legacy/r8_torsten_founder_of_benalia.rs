//! Torsten, Founder of Benalia as rules revision 8 holds it: Only the selected
//! cards are revealed. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DIG1: Filter = Filter::Or(&[Filter::CREATURE, Filter::LAND]);

card!(
    index = index::TORSTEN_FOUNDER_OF_BENALIA,
    oracle_id = "3b1c6c1e-e298-4f45-8ab7-e0bb5358e11f",
    scryfall_id = "0783b426-a527-42c1-9271-be28b229e1c6",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Torsten, Founder of Benalia",
        mana_cost = mana!("{5}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(7),
                reveal_all: false,
                reveal_chosen: true,
                filter: &DIG1,
                min_pick: 0,
                max_pick: u8::MAX,
                picked: PeekPickDest::Hand,
                rest: PeekRestDest::BottomOfLibrary { random: true },
                if_picked: &[]
            }]
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::CreateTokenN {
                token: &generated_tokens::SOLDIER_1_1_WHITE,
                amount: Amount::Fixed(7)
            }]
        ),
    ],
);
