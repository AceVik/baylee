//! Tangle Wire — {3} — Artifact
//! Oracle: Fading 4 (This artifact enters with four fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
//! Oracle: At the beginning of each player's upkeep, that player taps an untapped artifact, creature, or land they control for each fade counter on this artifact.
//! Set: NEM #139 — Nemesis | Scryfall ID: ad62f313-8a8a-4ffa-ada2-b12b76288729 | Oracle ID: c4ea0931-43e0-4214-9e0b-213eee3a7e69
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static TAPPABLE: Filter = Filter::And(&[
    Filter::Or(&[Filter::ARTIFACT, Filter::CREATURE, Filter::LAND]),
    Filter::Not(&Filter::Tapped),
    Filter::ControlledByChooser,
]);

card!(
    index = index::TANGLE_WIRE,
    oracle_id = "c4ea0931-43e0-4214-9e0b-213eee3a7e69",
    scryfall_id = "ad62f313-8a8a-4ffa-ada2-b12b76288729",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tangle Wire",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: counters::FADE,
            amount: Amount::Fixed(4)
        }],
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::IfCondition {
                condition: Condition::CountersOnSelf(counters::FADE, 1),
                then: &[Effect::RemoveCounterSelf {
                    kind: counters::FADE,
                    n: 1
                }],
                otherwise: &[Effect::SacrificeSelf]
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::ActivePlayer,
                    zone: ChooseZone::Battlefield,
                    filter: &TAPPABLE,
                    min: 255,
                    max: Amount::CountersOnSource(counters::FADE),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::TapAll {
                    filter: &Filter::IsRemembered
                }]
            }]
        ),
    ],
);
