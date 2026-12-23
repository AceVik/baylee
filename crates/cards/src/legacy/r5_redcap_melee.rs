//! Redcap Melee as rules revision 5 holds it: a nonred token that was dealt
//! damage cost no land. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static REM_COND1: Filter = Filter::And(&[
    Filter::Not(&Filter::IsToken),
    Filter::Not(&Filter::HasColor(ColorSet::from_slice(&[Color::Red]))),
]);

card!(
    index = index::REDCAP_MELEE,
    oracle_id = "1b78aa71-b554-45dc-a737-52cd74c3e7f1",
    scryfall_id = "6bd1dd34-d480-4dfd-9f82-73c4e24a11fc",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Redcap Melee",
        mana_cost = mana!("{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::DealDamage {
                amount: Amount::Fixed(4),
                target: TargetSpec::Object(&Filter::CREATURE_OR_PLANESWALKER)
            }],
            then: &[Effect::ForEachRemembered {
                filter: &REM_COND1,
                effects: &[Effect::SacrificeFilter {
                    who: PlayerRel::You,
                    filter: &Filter::LAND
                }]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::CREATURE_OR_PLANESWALKER
        )))
    ),],
);
