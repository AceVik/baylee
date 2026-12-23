//! Marshaling the Troops as rules revision 5 holds it: of the permanents chosen
//! to be tapped only the first is. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TAP_CHOICE1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Untapped]);

card!(
    index = index::MARSHALING_THE_TROOPS,
    oracle_id = "f82c628c-c01a-4a1c-af9a-e296ba50f12f",
    scryfall_id = "56e4df87-7908-4274-a07f-81d42be89f18",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Marshaling the Troops",
        mana_cost = mana!("{1}{G}"),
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
