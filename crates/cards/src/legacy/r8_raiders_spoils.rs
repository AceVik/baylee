//! Raiders' Spoils before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::WARRIOR),
    Filter::ControlledByYou,
]);

card!(
    index = index::RAIDERS_SPOILS,
    oracle_id = "45fd14b9-d66a-452d-add4-36f512fff9c2",
    scryfall_id = "cd3e423e-cb62-43e1-9d0c-e702f823c8e1",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Raiders' Spoils",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPT(1, 0)),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&TRIGGER1),
            &[Effect::PlayerMayPayLifeThen {
                player: PlayerRel::You,
                life: Amount::Fixed(1),
                effects: &[Effect::draw(1)]
            }]
        ),
    ],
);
