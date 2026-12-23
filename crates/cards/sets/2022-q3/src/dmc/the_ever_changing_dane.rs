//! The Ever-Changing 'Dane — {W}{U}{B} — Legendary Creature — Shapeshifter
//! Oracle: {1}, Sacrifice another creature: The Ever-Changing 'Dane becomes a copy of the sacrificed creature, except it has this ability.
//! Set: DMC #30 — Dominaria United Commander | Scryfall ID: a17c5b28-e7d1-4ca6-bf6b-0a4c8b757232 | Oracle ID: bda0468f-1c72-4d3d-ad94-15d446c75313
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]);

card!(
    index = index::THE_EVER_CHANGING_DANE,
    oracle_id = "bda0468f-1c72-4d3d-ad94-15d446c75313",
    scryfall_id = "a17c5b28-e7d1-4ca6-bf6b-0a4c8b757232",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Ever-Changing 'Dane",
        mana_cost = mana!("{W}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{1}", Sacrifice(&ANOTHER_CREATURE)),
        &[Effect::RememberCost {
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::BecomeCopy {
                    subject: TargetSlot::This,
                    subject_filter: None,
                    original: TargetSpec::EventObject,
                    original_is_second_target: false,
                    until_eot: false,
                    mods: &[CopyMod::KeepResolvingAbility]
                }]
            }]
        }]
    ),],
);
