//! Prototype Portal as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision
//! 3)`). A verbatim copy of the definition from before the fix, so a record
//! from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PROTOTYPE_PORTAL,
    oracle_id = "7f3b6c25-b855-4ea5-a8ad-d954a6cdffb7",
    scryfall_id = "e2ccdd3b-9c39-4785-99b9-64b5de1177be",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Prototype Portal",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ExileChosenFromHandWithSource(&Filter::ARTIFACT)]
            }]
        ),
        activated!(
            cost!("{X}", TapSelf),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::LinkedExile,
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::CreateTokenCopy {
                    target: TargetSpec::EventObject,
                    controller: PlayerRel::You,
                    amount: Amount::Fixed(1),
                    mods: &[],
                    tapped: false,
                    attacking: false,
                    haste_until_eot: false,
                    cleanup: CopyCleanup::None
                }],
                for_unchosen: &[]
            }],
            x_value = ActivationX::Defined(Amount::TotalManaValueInZone {
                zone: ZoneSel::LinkedExile,
                filter: &Filter::Any
            })
        ),
    ],
);
