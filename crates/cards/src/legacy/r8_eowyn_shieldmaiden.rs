//! Éowyn, Shieldmaiden before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
]);

static CHECK2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

card!(
    index = index::EOWYN_SHIELDMAIDEN,
    oracle_id = "98a2a642-a30a-43e7-b47f-4776c22d1cb0",
    scryfall_id = "dd4a00ff-2206-4e12-a0ab-61ed82c9e6c5",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Éowyn, Shieldmaiden",
        mana_cost = mana!("{2}{U}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[
            Effect::CreateTokenN {
                token: &generated_tokens::HUMAN_KNIGHT_2_2_RED_HASTE_TRAMPLE,
                amount: Amount::Fixed(2)
            },
            Effect::IfCondition {
                condition: Condition::ControlCount(&CHECK2, 6),
                then: &[Effect::draw(1)],
                otherwise: &[]
            }
        ],
        condition = Some(Condition::AmountAtLeast(
            Amount::EnteredThisTurn {
                filter: &COUNT1,
                from: None,
                to: ZoneRef::Battlefield,
                owner_or_ctrl: PlayerRel::You,
                exclude_source: true
            },
            1
        ))
    ),],
);
