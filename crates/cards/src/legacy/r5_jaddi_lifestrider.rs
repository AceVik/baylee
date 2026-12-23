//! Jaddi Lifestrider as rules revision 5 holds it: of the permanents chosen to
//! be tapped only the first is. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TAP_CHOICE1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Untapped]);

card!(
    index = index::JADDI_LIFESTRIDER,
    oracle_id = "9c8027b7-b823-4214-936c-91b7a8986228",
    scryfall_id = "2dff438a-925c-4fca-a2e3-3e9519b7afed",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Jaddi Lifestrider",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(2),
        toughness = Some(8),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CaptureAffected {
            first: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Battlefield,
                filter: &TAP_CHOICE1,
                min: 0,
                max: Amount::Fixed(255),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::TapEventObject],
                for_unchosen: &[]
            }],
            then: &[Effect::GainLife {
                amount: Amount::Times {
                    base: &Amount::RememberedCount,
                    factor: 2
                }
            }]
        }]
    ),],
);
