//! Behemoth of Vault 0 — {6} — Artifact Creature — Robot
//! Oracle: Trample
//! Oracle: When this creature enters, you get {E}{E}{E}{E} (four energy counters).
//! Oracle: When this creature dies, you may pay an amount of {E} equal to target nonland permanent's mana value. When you do, destroy that permanent.
//! Set: PIP #127 — Fallout | Scryfall ID: 592d6e5b-a94e-460c-ab2f-21fd842c3d9a | Oracle ID: 7d05ffe2-e52b-42af-87ca-6aae488b9f41
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BEHEMOTH_OF_VAULT_0,
    oracle_id = "7d05ffe2-e52b-42af-87ca-6aae488b9f41",
    scryfall_id = "592d6e5b-a94e-460c-ab2f-21fd842c3d9a",
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Behemoth of Vault 0",
        mana_cost = mana!("{6}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::ROBOT],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::Energy {
                who: PlayerRel::You,
                amount: Amount::Fixed(4)
            }]
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::MayPayEnergyEqualToTargetCmcThen {
                then: &[Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Always,
                    once: true,
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::FirstTarget,
                    effects: &[Effect::destroy(TargetSpec::EventObject)]
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::NONLAND)))
        ),
    ],
);
