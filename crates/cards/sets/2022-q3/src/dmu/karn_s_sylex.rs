//! Karn's Sylex — {3} — Legendary Artifact
//! Oracle: Karn's Sylex enters tapped.
//! Oracle: Players can't pay life to cast spells or to activate abilities that aren't mana abilities.
//! Oracle: {X}, {T}, Exile Karn's Sylex: Destroy each nonland permanent with mana value X or less. Activate only as a sorcery.
//! Set: DMU #234 — Dominaria United | Scryfall ID: 673a8676-0a93-4ca3-a786-63f138027e8a | Oracle ID: c5e817f9-a003-45b5-8e16-1746e6096166
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::KARN_S_SYLEX,
    oracle_id = "c5e817f9-a003-45b5-8e16-1746e6096166",
    scryfall_id = "673a8676-0a93-4ca3-a786-63f138027e8a",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Karn's Sylex",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        enter_modifiers = &[EnterModifier::Tapped],
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::Rule(StaticRule::CantPayWith(CostBan {
                life: true,
                life_for_mana: false,
                sacrifice: None,
            }))
        ),
        activated!(
            cost!("{X}", TapSelf, ExileSelf),
            &[Effect::destroy_all(&Filter::And(&[
                Filter::NONLAND,
                Filter::CmcAtMostX
            ]))],
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
