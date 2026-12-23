//! Ledev Champion as rules revision 5 holds it: of the permanents chosen to be
//! tapped only the first is. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TAP_CHOICE1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Untapped]);

card!(
    index = index::LEDEV_CHAMPION,
    oracle_id = "97b2aa77-122f-41e3-ba28-c7040dae0f01",
    scryfall_id = "bc4f508b-a48d-4462-9d89-ee2ead3a0847",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ledev Champion",
        mana_cost = mana!("{1}{G}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::KNIGHT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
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
        ),
        activated!(
            cost!("{3}{G}{W}"),
            &[Effect::CreateToken {
                token: &generated_tokens::SOLDIER_1_1_WHITE_LIFELINK
            }]
        ),
    ],
);
