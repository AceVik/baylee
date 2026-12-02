//! Clash of Realities — {3}{R} — Enchantment
//! Oracle: All Spirits have "When this permanent enters, you may have it deal 3 damage to target non-Spirit creature."
//! Oracle: Non-Spirit creatures have "When this creature enters, you may have it deal 3 damage to target Spirit creature."
//! Set: BOK #97 — Betrayers of Kamigawa | Scryfall ID: 064dcfb2-6088-49c9-89b2-88d63c9add53 | Oracle ID: 7ab18e48-f935-405b-8658-b49052d20529
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::SPIRIT)),
]);

static GRANTED_TRIGGER_2: AbilityDef = triggered!(
    Trigger::ETB,
    &[Effect::MayDo {
        effects: &[Effect::DealDamage {
            amount: Amount::Fixed(3),
            target: TargetSpec::Object(&TARGET1)
        }]
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
);

static TARGET3: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::SPIRIT),
]);

static GRANTED_TRIGGER_4: AbilityDef = triggered!(
    Trigger::ETB,
    &[Effect::MayDo {
        effects: &[Effect::DealDamage {
            amount: Amount::Fixed(3),
            target: TargetSpec::Object(&TARGET3)
        }]
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&TARGET3)))
);

card!(
    index = index::CLASH_OF_REALITIES,
    oracle_id = "7ab18e48-f935-405b-8658-b49052d20529",
    scryfall_id = "064dcfb2-6088-49c9-89b2-88d63c9add53",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Clash of Realities",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::HasSubtype(subtypes::creature::SPIRIT),
            Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_2)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::Not(&Filter::HasSubtype(subtypes::creature::SPIRIT))
            ]),
            Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_4)
        ),
    ],
);
