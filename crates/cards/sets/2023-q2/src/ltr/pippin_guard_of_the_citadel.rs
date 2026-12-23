//! Pippin, Guard of the Citadel — {W}{U} — Legendary Creature — Halfling Soldier
//! Oracle: Vigilance, ward {1}
//! Oracle: {T}: Another target creature you control gains protection from the card type of your choice until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything of that type.)
//! Set: LTR #218 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: 08b7a4d8-1183-430e-8ea4-016844f33200 | Oracle ID: 25afddd2-6e48-4742-b34e-e3b5def7c0fd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Not(&Filter::This)]);

card!(
    index = index::PIPPIN_GUARD_OF_THE_CITADEL,
    oracle_id = "25afddd2-6e48-4742-b34e-e3b5def7c0fd",
    scryfall_id = "08b7a4d8-1183-430e-8ea4-016844f33200",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::VIGILANCE,
    faces = &[face!(
        name = "Pippin, Guard of the Citadel",
        mana_cost = mana!("{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HALFLING, subtypes::creature::SOLDIER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 1 },
        activated!(
            Cost::TAP,
            &[Effect::ChooseOne {
                choices: &[
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::ARTIFACT),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::HasType(TypeSet::BATTLE)),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::CREATURE),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::ENCHANTMENT),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::INSTANT),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::HasType(TypeSet::KINDRED)),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::LAND),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::PLANESWALKER),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::ProtectionFrom(&Filter::SORCERY),
                        duration: Duration::UntilEndOfTurn
                    },
                ]
            }],
            target = Some(TargetSpec::Object(&ANOTHER))
        ),
    ],
);
