//! Keldon Firebombers as rules revision 6 holds it: one player gives up what
//! they do not keep before the next is asked. Fixed in revision 7
//! (`COMPAT(rules_revision 7)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHOOSE1: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByChooser]);

card!(
    index = index::KELDON_FIREBOMBERS,
    oracle_id = "d5e02fa5-827e-414b-acb5-932de4bb3ee3",
    scryfall_id = "d3fc78b5-c259-4c67-810c-99655e72c2da",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Keldon Firebombers",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::RepeatEach {
            domain: RepeatDomain::EachPlayer,
            effects: &[Effect::ChooseCardEx {
                chooser: PlayerRel::EventPlayer,
                zone: ChooseZone::Battlefield,
                filter: &CHOOSE1,
                min: 3,
                max: Amount::Fixed(3),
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
        }]
    ),],
);
