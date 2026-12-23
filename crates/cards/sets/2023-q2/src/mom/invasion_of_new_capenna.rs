//! Invasion of New Capenna // Holy Frazzle-Cannon — {W}{B} — Battle — Siege // Artifact — Equipment
//! Oracle: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
//! Oracle: When this Siege enters, you may sacrifice an artifact or creature. When you do, exile target artifact or creature an opponent controls.
//! Oracle: Whenever equipped creature attacks, put a +1/+1 counter on that creature and each other creature you control that shares a creature type with it.
//! Oracle: Equip {1}
//! Set: MOM #238 — March of the Machine | Scryfall ID: f5926c8e-8049-418e-9a84-f8558e5ba9d1 | Oracle ID: 530dc119-e266-4525-abe9-7fab599e9de2
//! Face: Invasion of New Capenna — {W}{B} — Battle — Siege
//! Face: Holy Frazzle-Cannon —  — Artifact — Equipment
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ARTIFACT_OR_CREATURE: Filter = Filter::And(&[
    Filter::Or(&[Filter::ARTIFACT, Filter::CREATURE]),
    Filter::ControlledByYou,
]);
static THEIRS: Filter = Filter::And(&[
    Filter::Or(&[Filter::ARTIFACT, Filter::CREATURE]),
    Filter::ControlledByOpponent,
]);
/// "That creature and each other creature you control that shares a creature
/// type with it."
static THE_KIN: Filter = Filter::Or(&[
    Filter::Reference,
    Filter::And(&[
        Filter::YOUR_CREATURE,
        Filter::Shares(Shared::CreatureType, SharedWith::Reference),
    ]),
]);

card!(
    index = index::INVASION_OF_NEW_CAPENNA,
    oracle_id = "530dc119-e266-4525-abe9-7fab599e9de2",
    scryfall_id = "f5926c8e-8049-418e-9a84-f8558e5ba9d1",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Invasion of New Capenna",
            mana_cost = mana!("{W}{B}"),
            types = TypeSet::BATTLE,
            subtypes = &[subtypes::battle::SIEGE],
            defense = Some(4),
            abilities = &[triggered!(
                Trigger::ETB,
                &[Effect::PlayerMayPayCostThen {
                    player: PlayerRel::You,
                    cost: &CostPart::Sacrifice(&ARTIFACT_OR_CREATURE),
                    effect: &Effect::ReflexiveTrigger {
                        when: ReflexiveWhen::Always,
                        once: true,
                        condition: None,
                        targets: Some(TargetReq::one(TargetSpec::Object(&THEIRS))),
                        remember: TriggerRemember::None,
                        effects: &[Effect::exile(TargetSpec::Object(&THEIRS))]
                    }
                }]
            ),],
        ),
        face!(
            name = "Holy Frazzle-Cannon",
            types = TypeSet::ARTIFACT,
            subtypes = &[subtypes::artifact::EQUIPMENT],
            abilities = &[
                equip!(cost!("{1}")),
                triggered!(
                    Trigger::Attacks(&Filter::AttachedToBySource),
                    &[Effect::AddCounterFilter {
                        filter: &THE_KIN,
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(1)
                    }]
                ),
            ],
            color_indicator = ColorSet::from_slice(&[Color::White, Color::Black]),
        ),
    ],
);
