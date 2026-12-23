//! Tatsumasa, the Dragon's Fang — {6} — Legendary Artifact — Equipment
//! Oracle: Equipped creature gets +5/+5.
//! Oracle: {6}, Exile Tatsumasa: Create a 5/5 blue Dragon Spirit creature token with flying. Return Tatsumasa to the battlefield under its owner's control when that token dies.
//! Oracle: Equip {3}
//! Set: CHK #270 — Champions of Kamigawa | Scryfall ID: 98d3bc63-8814-46e7-a6ee-dd5b94a8257e | Oracle ID: ab739c7e-246a-45ac-bbec-ba44d044dd03
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TATSUMASA_THE_DRAGON_S_FANG,
    oracle_id = "ab739c7e-246a-45ac-bbec-ba44d044dd03",
    scryfall_id = "98d3bc63-8814-46e7-a6ee-dd5b94a8257e",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tatsumasa, the Dragon's Fang",
        mana_cost = mana!("{6}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(5, 5)
        ),
        activated!(
            cost!("{6}", ExileSelf),
            &[
                Effect::CreateToken {
                    token: &generated_tokens::DRAGON_SPIRIT_5_5_BLUE_FLYING
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::OnTrigger {
                        trigger: &Trigger::Dies(&Filter::This),
                        watch: TriggerRemember::EachCreatedToken,
                        duration: DelayedDuration::OneShot
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::Source,
                    effects: &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: true,
                        tapped: false,
                        face: None,
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }]
                },
            ]
        ),
        equip!(cost!("{3}")),
    ],
);
