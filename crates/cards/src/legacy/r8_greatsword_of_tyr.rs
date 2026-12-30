//! Greatsword of Tyr before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByDefendingPlayer]);

card!(
    index = index::GREATSWORD_OF_TYR,
    oracle_id = "81a602b6-a4f9-4534-a84e-2fa7556c2309",
    scryfall_id = "50088a60-642b-47ed-a289-ef0b617b688f",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Greatsword of Tyr",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{W}")),
        triggered!(
            Trigger::Attacks(&Filter::AttachedToBySource),
            &[
                Effect::AddCounterFilter {
                    filter: &Filter::Reference,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                },
                Effect::TapTarget
            ],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET1)))
        ),
    ],
);
