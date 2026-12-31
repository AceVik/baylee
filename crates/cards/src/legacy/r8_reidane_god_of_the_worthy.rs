//! Reidane, God of the Worthy // Valkmira, Protector's Shield before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENTER1: Filter = Filter::And(&[
    Filter::LAND,
    Filter::HasSupertype(SupertypeSet::SNOW),
    Filter::ControlledByOpponent,
]);

static TRIGGER2: Filter = Filter::And(&[Filter::ControlledByYou, Filter::Another]);

card!(
    index = index::REIDANE_GOD_OF_THE_WORTHY,
    oracle_id = "35ae7b25-6d0f-49f8-a40d-dd2cf88e6f44",
    scryfall_id = "3606519e-5677-4c21-a34e-be195b6669fa",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Reidane, God of the Worthy",
            mana_cost = mana!("{2}{W}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::GOD],
            power = Some(2),
            toughness = Some(3),
            keywords = KeywordSet::FLYING.union(KeywordSet::VIGILANCE),
            abilities = &[
                AbilityDef::Replacement(ReplacementRule::EnterTapped(&ENTER1)),
                static_ability!(
                    Filter::And(&[
                        Filter::NONCREATURE,
                        Filter::CmcAtLeast(4),
                        Filter::ControlledByOpponent
                    ]),
                    Modifier::SpellsCostMore(2)
                ),
            ],
        ),
        face!(
            name = "Valkmira, Protector's Shield",
            mana_cost = mana!("{3}{W}"),
            types = TypeSet::ARTIFACT,
            supertypes = SupertypeSet::LEGENDARY,
            abilities = &[
                static_ability!(
                    Filter::ControlledByYou,
                    Modifier::PreventDamagePerSource {
                        sources: &Filter::ControlledByOpponent,
                        include_you: true,
                        combat_only: false,
                        amount: Amount::Fixed(1)
                    }
                ),
                triggered!(
                    Trigger::TargetedByOpponent {
                        filter: &TRIGGER2,
                        you: true
                    },
                    &[Effect::PlayerMayPayOr {
                        player: PlayerRel::EventPlayer,
                        mana: Amount::Fixed(1),
                        effect: &Effect::CounterEventSpellOrAbility
                    }]
                ),
            ],
        ),
    ],
);
