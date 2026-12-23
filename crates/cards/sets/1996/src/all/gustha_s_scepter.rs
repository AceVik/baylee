//! Gustha's Scepter — {0} — Artifact
//! Oracle: {T}: Exile a card from your hand face down. You may look at it for as long as it remains exiled.
//! Oracle: {T}: Return a card you own exiled with this artifact to your hand.
//! Oracle: When you lose control of this artifact, put all cards exiled with this artifact into their owner's graveyard.
//! Set: ME2 #209 — Masters Edition II | Scryfall ID: 7d4f3248-2b3f-42b3-9a9f-77309bb46c34 | Oracle ID: 120e9013-b07b-49d9-8b86-f6c26315581d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GUSTHA_S_SCEPTER,
    oracle_id = "120e9013-b07b-49d9-8b86-f6c26315581d",
    scryfall_id = "7d4f3248-2b3f-42b3-9a9f-77309bb46c34",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Gustha's Scepter",
        mana_cost = mana!("{0}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        activated!(
            cost!(TapSelf),
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::You),
                    filter: &Filter::Any,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::ExileFaceDown {
                    cards: HiddenCards::Defined(DefinedObjects::Remembered),
                    seen_by: HiddenSight::You
                }]
            }]
        ),
        activated!(
            cost!(TapSelf),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::LinkedExile,
                filter: &Filter::OwnedByYou,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Hand,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }]
        ),
        triggered!(
            Trigger::YouLoseControlOfThis,
            &[Effect::MoveLinkedExile {
                filter: &Filter::Any,
                to: ZoneRef::Graveyard
            }]
        ),
    ],
);
