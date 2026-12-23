//! Draco — {16} — Artifact Creature — Dragon
//! Oracle: Domain — This spell costs {2} less to cast for each basic land type among lands you control.
//! Oracle: Flying
//! Oracle: Domain — At the beginning of your upkeep, sacrifice this creature unless you pay {10}. This cost is reduced by {2} for each basic land type among lands you control.
//! Set: PLS #131 — Planeshift | Scryfall ID: 212e3edb-62f1-4680-884f-70323547f8ad | Oracle ID: 6157ade6-9037-4339-869b-493fdee71dcf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "{2} for each basic land type among lands you control": what the domain takes off both costs.
static DOMAIN: Amount = Amount::Times {
    base: &Amount::BasicLandTypesAmong(&Filter::YOUR_LAND),
    factor: 2,
};

card!(
    index = index::DRACO,
    oracle_id = "6157ade6-9037-4339-869b-493fdee71dcf",
    scryfall_id = "212e3edb-62f1-4680-884f-70323547f8ad",
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Draco",
        mana_cost = mana!("{16}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(9),
        toughness = Some(9),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::SpellsCostLessByAmount(DOMAIN),
            zone = ZoneRef::Stack
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayThenElse {
                player: PlayerRel::You,
                mana: Amount::Difference {
                    left: &Amount::Fixed(10),
                    right: &DOMAIN
                },
                paid: &[],
                unpaid: &[Effect::SacrificeSelf],
            }]
        ),
    ],
);
