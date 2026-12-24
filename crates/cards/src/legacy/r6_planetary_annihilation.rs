//! Planetary Annihilation as rules revision 6 holds it: one player gives up
//! what they do not keep before the next is asked. Fixed in revision 7
//! (`COMPAT(rules_revision 7)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static CHOOSE1: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByChooser]);

card!(
    index = index::PLANETARY_ANNIHILATION,
    oracle_id = "1d45f248-5b83-4377-a3ba-4eae48e63ca1",
    scryfall_id = "8695796f-b6ed-46db-b1b8-07ed0cc5a5e5",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Planetary Annihilation",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::RepeatEach {
            domain: RepeatDomain::EachPlayer,
            effects: &[Effect::ChooseCardEx {
                chooser: PlayerRel::EventPlayer,
                zone: ChooseZone::Battlefield,
                filter: &CHOOSE1,
                min: 6,
                max: Amount::Fixed(6),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[Effect::RepeatEachObject {
                    zone: ZoneSel::Battlefield,
                    filter: &Filter::Any,
                    only_found: true,
                    then: &[Effect::SacrificeEvent]
                }]
            }]
        },
        Effect::DealDamageEach {
            amount: Amount::Fixed(6),
            filter: &Filter::CREATURE
        }
    ]),],
);
