//! Siege Striker as rules revision 5 holds it: of the permanents chosen to be
//! tapped only the first is. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TAP_CHOICE1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Untapped]);

card!(
    index = index::SIEGE_STRIKER,
    oracle_id = "12dd664c-a279-4adc-b6cb-bec22eedca5c",
    scryfall_id = "7a0ffa89-e6ee-466c-8edc-dd24c8b52e80",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::DOUBLE_STRIKE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Siege Striker",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(1),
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
