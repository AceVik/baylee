//! Rage Extractor — {4}{R/P} — Artifact
//! Oracle: ({R/P} can be paid with either {R} or 2 life.)
//! Oracle: Whenever you cast a spell with {H} in its mana cost, this artifact deals damage equal to that spell's mana value to any target.
//! Set: NPH #91 — New Phyrexia | Scryfall ID: d8cebc2c-a46b-4459-b62b-7fce1a744b11 | Oracle ID: e45f0a12-e1ca-432f-a208-9359dd18513d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static PHYREXIAN: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Is(Trait::PhyrexianManaInCost),
]);

card!(
    index = index::RAGE_EXTRACTOR,
    oracle_id = "e45f0a12-e1ca-432f-a208-9359dd18513d",
    scryfall_id = "d8cebc2c-a46b-4459-b62b-7fce1a744b11",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rage Extractor",
        mana_cost = mana!("{4}{R/P}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&PHYREXIAN),
        &[Effect::DealDamage {
            amount: Amount::EventManaValue,
            target: TargetSpec::AnyTarget
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    ),],
);
