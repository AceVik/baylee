//! Firefright Mage as rules revision 7 holds it: its target had to be the
//! player's own, though the card does not say whose. Fixed in revision 8
//! (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::LacksType(TypeSet::ARTIFACT),
    Filter::Not(&Filter::HasColor(ColorSet::from_slice(&[Color::Red]))),
]);

card!(
    index = index::FIREFRIGHT_MAGE,
    oracle_id = "9a0bb238-f832-4b37-97ae-520899798e7a",
    scryfall_id = "a6e1f374-d5fc-4f39-ad2a-2c9dad74efd3",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Firefright Mage",
        mana_cost = mana!("{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GOBLIN, subtypes::creature::SPELLSHAPER],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{1}{R}", TapSelf, Discard(&Filter::Any)),
        &[Effect::ModifyTargets {
            modifier: Modifier::CantBeBlockedBy(&BLOCKER1),
            duration: Duration::UntilEndOfTurn
        }],
        target = Some(TargetSpec::Object(&Filter::YOUR_CREATURE))
    ),],
);
