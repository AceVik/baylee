//! Rohgahh, Kher Keep Overlord before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::KOBOLD),
    Filter::ControlledByYou,
]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DRAGON),
    Filter::ControlledByYou,
]);

card!(
    index = index::ROHGAHH_KHER_KEEP_OVERLORD,
    oracle_id = "a14c692e-dce6-4121-84ec-7fa28ffe4d6b",
    scryfall_id = "84e87400-cc3f-4476-b177-2c36a65f277b",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Rohgahh, Kher Keep Overlord",
        mana_cost = mana!("{3}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::KOBOLD, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::KOBOLD),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(2, 2)
        ),
        triggered!(
            Trigger::SpellCast(&TRIGGER1),
            &[Effect::PlayerMayPayThen {
                player: PlayerRel::You,
                mana: Amount::Fixed(2),
                effects: &[Effect::CreateToken {
                    token: &generated_tokens::DRAGON_4_4_RED_FLYING
                }]
            }]
        ),
        triggered!(
            Trigger::SpellCast(&TRIGGER2),
            &[Effect::CreateToken {
                token: &generated_tokens::KOBOLDS_OF_KHER_KEEP_0_1_RED
            }]
        ),
    ],
);
