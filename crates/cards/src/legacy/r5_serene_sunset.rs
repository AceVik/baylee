//! Serene Sunset as rules revision 5 holds it: the effect fell on the first of its
//! targets alone. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SERENE_SUNSET,
    oracle_id = "e2ef027d-0ef7-4c8b-a594-3918290b02d9",
    scryfall_id = "0a6ded26-b748-406d-8740-9b8590be2bb1",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Serene Sunset",
        mana_cost = mana!("{X}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::continuous(
            &Filter::This,
            Modifier::PreventDamageFromIt,
            Duration::UntilEndOfTurn
        )],
        targets = Some(TargetReq::x_targets(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
