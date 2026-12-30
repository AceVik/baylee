//! Moxite Refinery before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MOXITE_REFINERY,
    oracle_id = "3fe9367b-def1-4820-9e23-92ce3d7a4afc",
    scryfall_id = "ad617991-21c0-47c6-bc84-6e7c33edf7ee",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Moxite Refinery",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[modal_activated!(
        cost!(
            "{2}",
            TapSelf,
            RemoveAnyCounterX {
                kind: None,
                filter: &Filter::ARTIFACT_OR_CREATURE
            }
        ),
        &[
            mode!(
                &[Effect::AddCounter {
                    kind: CounterKind::Charge,
                    amount: Amount::X
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)))
            ),
            mode!(
                &[Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::X
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
            )
        ],
        timing = ActivationTiming::SorcerySpeed
    ),],
);
