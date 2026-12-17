//! Soul Foundry as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SOUL_FOUNDRY,
    oracle_id = "47068c31-d07d-473c-aa89-6de8625f74df",
    scryfall_id = "6c7a441b-e4af-41ba-85a4-fcb4f40534c3",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Soul Foundry",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ExileChosenFromHandWithSource(&Filter::CREATURE)]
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
