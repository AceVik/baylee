//! Soul Seizer // Ghastly Haunting — {3}{U}{U} — Creature — Spirit // Enchantment — Aura
//! Oracle: Flying
//! Oracle: When this creature deals combat damage to a player, you may transform it. If you do, attach it to target creature that player controls.
//! Oracle: Enchant creature
//! Oracle: You control enchanted creature.
//! Set: DKA #50 — Dark Ascension | Scryfall ID: f500cb95-d5ea-4cf2-920a-f1df45a9059b | Oracle ID: 98950aaf-d0b8-420b-9e6a-c7d07d0f8588
//! Face: Soul Seizer — {3}{U}{U} — Creature — Spirit
//! Face: Ghastly Haunting —  — Enchantment — Aura
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SOUL_SEIZER,
    oracle_id = "98950aaf-d0b8-420b-9e6a-c7d07d0f8588",
    scryfall_id = "f500cb95-d5ea-4cf2-920a-f1df45a9059b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Soul Seizer",
            mana_cost = mana!("{3}{U}{U}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::SPIRIT],
            power = Some(1),
            toughness = Some(3),
            keywords = KeywordSet::FLYING,
            abilities = &[
                // What can't transform (CR 701.27d) stays a creature, which is attached to
                // nothing.
                triggered!(
                    Trigger::DealsCombatDamageToPlayer(&Filter::This),
                    &[Effect::MayDo {
                        effects: &[
                            Effect::SetState {
                                subject: StateSubject::Source,
                                transition: StateTransition::Transform,
                                if_cant: &[]
                            },
                            Effect::AttachSelf {
                                target: TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE)
                            }
                        ]
                    }],
                    targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(
                        &Filter::CREATURE
                    )))
                ),
            ],
        ),
        face!(
            name = "Ghastly Haunting",
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::AURA],
            abilities = &[
                spell!(
                    &[Effect::AttachSelf {
                        target: TargetSpec::Object(&Filter::CREATURE)
                    }],
                    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
                ),
                static_ability!(Filter::AttachedToBySource, Modifier::GainControl),
            ],
            castable_from_hand = false,
        ),
    ],
);
