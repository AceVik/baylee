//! Supernatural Rescue — {3}{W} — Enchantment — Aura
//! Oracle: This spell has flash as long as you control a Spirit.
//! Oracle: When you cast this spell, tap up to two target creatures you don't control.
//! Oracle: Enchant creature you control
//! Oracle: Enchanted creature gets +1/+2.
//! Set: VOW #37 — Innistrad: Crimson Vow | Scryfall ID: 960ca69c-916d-4af3-82a4-5f6fb614d6a4 | Oracle ID: a77510ef-baf0-4cc5-b659-6aaaed0b02f4
// IMPLEMENTED — hand-authored: the card script leaves out "you control" for the
// enchanted creature.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SPIRIT),
    Filter::ControlledByYou,
]);

static TARGET2: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::SUPERNATURAL_RESCUE,
    oracle_id = "a77510ef-baf0-4cc5-b659-6aaaed0b02f4",
    scryfall_id = "960ca69c-916d-4af3-82a4-5f6fb614d6a4",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Supernatural Rescue",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::YOUR_CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLASH),
            zone = ZoneRef::NotBattlefield,
            condition = Some(Condition::ControlCount(&CHECK1, 1))
        ),
        triggered!(
            Trigger::SpellCast(&Filter::This),
            &[Effect::TapTarget],
            targets = Some(TargetReq::up_to(TargetSpec::Object(&TARGET2), 2))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 2)
        ),
    ],
);
