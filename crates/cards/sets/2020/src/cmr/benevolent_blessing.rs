//! Benevolent Blessing — {1}{W} — Enchantment — Aura
//! Oracle: Flash
//! Oracle: Enchant creature
//! Oracle: As this Aura enters, choose a color.
//! Oracle: Enchanted creature has protection from the chosen color. This effect doesn't remove Auras and Equipment you control that are already attached to it.
//! Set: CMR #13 — Commander Legends | Scryfall ID: 0d5c2401-da2c-46f9-b850-f37edcbb85cd | Oracle ID: 9472c96a-2827-4af6-a6a1-b6749a5e9069
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOURS: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Or(&[
        Filter::HasSubtype(subtypes::enchantment::AURA),
        Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    ]),
]);

card!(
    index = index::BENEVOLENT_BLESSING,
    oracle_id = "9472c96a-2827-4af6-a6a1-b6749a5e9069",
    scryfall_id = "0d5c2401-da2c-46f9-b850-f37edcbb85cd",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLASH,
    faces = &[face!(
        name = "Benevolent Blessing",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
        enter_modifiers = &[EnterModifier::ChooseColor],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::ProtectionBy(ProtectionBy::Keeping {
                from: &Filter::OfSourceChosenColor,
                keeps: &YOURS
            })
        ),
    ],
);
