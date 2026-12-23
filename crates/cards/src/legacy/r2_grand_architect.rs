//! Grand Architect as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::ARTIFACT]);

static COST2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasColor(ColorSet::from_slice(&[Color::Blue])),
    Filter::ControlledByYou,
]);

card!(
    index = index::GRAND_ARCHITECT,
    oracle_id = "7af1d7f9-058a-4ccb-96b7-fc391b615c09",
    scryfall_id = "14ce909d-a53e-4711-a9fd-b110433d460f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Grand Architect",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VEDALKEN, subtypes::creature::ARTIFICER],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasColor(ColorSet::from_slice(&[Color::Blue])),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!("{U}"),
            &[Effect::continuous(
                &Filter::This,
                Modifier::SetColor(ColorSet::from_slice(&[Color::Blue])),
                Duration::UntilEndOfTurn
            )],
            target = Some(TargetSpec::Object(&TARGET1))
        ),
        mana_ability!(
            cost!(TapOther(&COST2)),
            &[Effect::mana(ManaColor::Colorless, 2).restricted_for(
                &Filter::ARTIFACT,
                SpendRider::None,
                ManaUse::SpellsOrAbilities
            )]
        ),
    ],
);
