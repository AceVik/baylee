//! Spectra Ward — {3}{W}{W} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: Enchanted creature gets +2/+2 and has protection from each color. This effect doesn't remove Auras. (It can't be blocked, targeted, or dealt damage by anything that's white, blue, black, red, or green.)
//! Set: M15 #36 — Magic 2015 | Scryfall ID: 69c1b7a2-a4ff-485c-9fe5-04c88e5e8886 | Oracle ID: effb99e6-db1b-4ada-879d-431d9d13d4b7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EVERY_COLOR: Filter = Filter::HasColor(ColorSet::ALL);

card!(
    index = index::SPECTRA_WARD,
    oracle_id = "effb99e6-db1b-4ada-879d-431d9d13d4b7",
    scryfall_id = "69c1b7a2-a4ff-485c-9fe5-04c88e5e8886",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Spectra Ward",
        mana_cost = mana!("{3}{W}{W}"),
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
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(2, 2)),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::ProtectionBy(ProtectionBy::Keeping {
                from: &EVERY_COLOR,
                keeps: &Filter::HasSubtype(subtypes::enchantment::AURA)
            })
        ),
    ],
);
