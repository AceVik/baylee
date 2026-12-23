//! Orphans of the Wheat as rules revision 5 holds it: of the permanents chosen
//! to be tapped only the first is. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TAP_CHOICE1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Untapped]);

card!(
    index = index::ORPHANS_OF_THE_WHEAT,
    oracle_id = "f758bad0-8f36-4985-ad1d-66b695f3bbb6",
    scryfall_id = "8ef4aab1-8bc0-4652-91d7-3e8b20b411ad",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Orphans of the Wheat",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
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
            then: &[Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::RememberedCount,
                toughness: Amount::RememberedCount,
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        }]
    ),],
);
