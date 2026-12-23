//! Psionic Sliver as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRANTED_ACTIVATED_1: AbilityDef = activated!(
    Cost::TAP,
    &[
        Effect::DealDamage {
            amount: Amount::Fixed(2),
            target: TargetSpec::AnyTarget
        },
        Effect::DealDamage {
            amount: Amount::Fixed(3),
            target: TargetSpec::ThisObject
        }
    ],
    target = Some(TargetSpec::AnyTarget)
);

card!(
    index = index::PSIONIC_SLIVER,
    oracle_id = "ea79d4ee-c7b5-4687-9e33-22f98e46e8ec",
    scryfall_id = "2559ca03-4442-47c5-bd6e-84e71cfa6ca5",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Psionic Sliver",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SLIVER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[static_ability!(
        Filter::HasSubtype(subtypes::creature::SLIVER),
        Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_1)
    ),],
);
