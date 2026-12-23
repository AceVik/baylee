//! Harmony of Nature as rules revision 5 holds it: of the permanents chosen to
//! be tapped only the first is. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TAP_CHOICE1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Untapped]);

card!(
    index = index::HARMONY_OF_NATURE,
    oracle_id = "6c943c9d-090b-41c1-9003-24c91601e589",
    scryfall_id = "e3fa08d9-d41b-4696-b81a-42c8eebdeb49",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Harmony of Nature",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::CaptureAffected {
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
                factor: 4
            }
        }]
    }]),],
);
