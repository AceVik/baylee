//! Fealty to the Realm — {4}{U} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: When this Aura enters, you become the monarch.
//! Oracle: The monarch controls enchanted creature.
//! Oracle: Enchanted creature attacks each combat if able and can't attack you.
//! Set: LTC #21 — Tales of Middle-earth Commander | Scryfall ID: 017a5dbf-5773-448d-abf3-9a3d42bde9e5 | Oracle ID: c0128941-240a-4ca1-9816-b32f47523fdb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;
use baylee_core::ids::Defender;

card!(
    index = index::FEALTY_TO_THE_REALM,
    oracle_id = "c0128941-240a-4ca1-9816-b32f47523fdb",
    scryfall_id = "017a5dbf-5773-448d-abf3-9a3d42bde9e5",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fealty to the Realm",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(Trigger::ETB, &[Effect::BecomeMonarch]),
        static_ability!(Filter::AttachedToBySource, Modifier::ControlledByMonarch),
        static_ability!(Filter::AttachedToBySource, Modifier::AttacksEachCombat),
        static_ability!(Filter::AttachedToBySource, Modifier::CantAttackYou),
    ],
);
