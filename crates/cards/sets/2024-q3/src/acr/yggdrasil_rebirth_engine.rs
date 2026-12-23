//! Yggdrasil, Rebirth Engine — {3} — Legendary Artifact
//! Oracle: When Yggdrasil enters, exile all creature cards from your graveyard.
//! Oracle: {T}: Exile the top three cards of your library.
//! Oracle: {4}, {T}: Put a creature card exiled with Yggdrasil onto the battlefield under your control. It gains haste until end of turn. Activate only as a sorcery.
//! Set: ACR #78 — Assassin's Creed | Scryfall ID: f240a9ef-06cd-4c48-ba97-fea1e55f20e2 | Oracle ID: 7617a6f7-c83b-4ee5-a681-c7e164456526
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::YGGDRASIL_REBIRTH_ENGINE,
    oracle_id = "7617a6f7-c83b-4ee5-a681-c7e164456526",
    scryfall_id = "f240a9ef-06cd-4c48-ba97-fea1e55f20e2",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Yggdrasil, Rebirth Engine",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::You),
                filter: &Filter::CREATURE,
                min: 0,
                max: Amount::Fixed(0),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::ExileLinked,
                then: &[],
                for_unchosen: &[]
            }]
        ),
        activated!(
            cost!(TapSelf),
            &[Effect::CaptureAffected {
                first: &[Effect::ExileTop {
                    who: PlayerRel::You,
                    count: Amount::Fixed(3)
                }],
                then: &[Effect::LinkRemembered]
            }]
        ),
        activated!(
            cost!("{4}", TapSelf),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::LinkedExile,
                filter: &Filter::CREATURE,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: false },
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::ModifyEvent {
                    modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                    duration: Duration::UntilEndOfTurn
                }],
                for_unchosen: &[]
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
