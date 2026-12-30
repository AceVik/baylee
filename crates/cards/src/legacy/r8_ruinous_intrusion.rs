//! Ruinous Intrusion before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RUINOUS_INTRUSION,
    oracle_id = "4f945baa-40a9-4494-b2f9-f1926f3fec84",
    scryfall_id = "47f8c11f-8171-416a-a4a3-6530ca3ba7a6",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ruinous Intrusion",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::exile(TargetSpec::Object(&Filter::ARTIFACT_OR_ENCHANTMENT)),
            Effect::WithSecondTarget(&[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::TargetCmc
            }])
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ARTIFACT_OR_ENCHANTMENT
        ))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
