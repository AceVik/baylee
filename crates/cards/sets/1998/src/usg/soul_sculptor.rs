//! Soul Sculptor — {2}{W} — Creature — Human
//! Oracle: {1}{W}, {T}: Target creature becomes an enchantment and loses all abilities until a player casts a creature spell.
//! Set: USG #53 — Urza's Saga | Scryfall ID: fe6ef073-1c83-47a4-b19d-86fb8bed5db9 | Oracle ID: d407abd0-69a9-405d-ab69-75b379a45780
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SOUL_SCULPTOR,
    oracle_id = "d407abd0-69a9-405d-ab69-75b379a45780",
    scryfall_id = "fe6ef073-1c83-47a4-b19d-86fb8bed5db9",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Soul Sculptor",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{1}{W}", TapSelf),
        &[
            Effect::ModifyTargets {
                modifier: Modifier::BecomeTypes {
                    types: TypeSet::ENCHANTMENT,
                    subtypes: &[]
                },
                duration: Duration::UntilSpellCast(&Filter::CREATURE)
            },
            Effect::ModifyTargets {
                modifier: Modifier::LoseAllAbilities,
                duration: Duration::UntilSpellCast(&Filter::CREATURE)
            },
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
