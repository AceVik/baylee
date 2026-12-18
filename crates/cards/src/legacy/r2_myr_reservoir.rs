//! Myr Reservoir as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPEND1: Filter = Filter::HasSubtype(subtypes::creature::MYR);

static TARGET2: Filter = Filter::HasSubtype(subtypes::creature::MYR);

card!(
    index = index::MYR_RESERVOIR,
    oracle_id = "82b327c6-5cd9-4bee-bef4-860522bded9c",
    scryfall_id = "60678391-44b2-4525-94dc-ffc5a433b79b",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Myr Reservoir",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 2).restricted_for(
            &SPEND1,
            SpendRider::None,
            ManaUse::SpellsOrAbilities
        )]),
        activated!(
            cost!("{3}", TapSelf),
            &[Effect::GraveyardToHand {
                target: TargetSpec::CardInGraveyard(&TARGET2, PlayerRel::You)
            }],
            target = Some(TargetSpec::CardInGraveyard(&TARGET2, PlayerRel::You))
        ),
    ],
);
