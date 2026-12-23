//! Floating Shield — {2}{W} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: As this Aura enters, choose a color.
//! Oracle: Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
//! Oracle: Sacrifice this Aura: Target creature gains protection from the chosen color until end of turn.
//! Set: TOR #5 — Torment | Scryfall ID: 4dbda39b-a998-4ad9-95df-72ed9556c390 | Oracle ID: 332716fb-cc1c-4a6f-b7d4-bd7f13cfa438
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FLOATING_SHIELD,
    oracle_id = "332716fb-cc1c-4a6f-b7d4-bd7f13cfa438",
    scryfall_id = "4dbda39b-a998-4ad9-95df-72ed9556c390",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Floating Shield",
        mana_cost = mana!("{2}{W}"),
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
            Modifier::ProtectionFrom(&Filter::And(&[
                Filter::OfSourceChosenColor,
                Filter::Not(&Filter::This),
            ]))
        ),
        activated!(
            cost!(SacrificeSelf),
            &[Effect::ModifyTargets {
                modifier: Modifier::AsItBegins(AtTheStart::ProtectionFromChosenColor),
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        ),
    ],
);
