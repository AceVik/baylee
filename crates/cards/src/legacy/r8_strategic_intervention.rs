//! Strategic Intervention before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByDefendingPlayer]);

card!(
    index = index::STRATEGIC_INTERVENTION,
    oracle_id = "b8d019fa-3893-453e-a46d-aa53fc3f2f0e",
    scryfall_id = "31bee242-ce53-4c87-8410-1cdacdc56eaf",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Strategic Intervention",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::AttacksAlone(&Filter::YOUR_CREATURE),
        &[
            Effect::PumpFilter {
                filter: &Filter::Reference,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::TapTarget
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET1)))
    ),],
);
