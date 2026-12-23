//! Realmbreaker, the Invasion Tree — {3} — Legendary Artifact
//! Oracle: {2}, {T}: Target opponent mills three cards. Put a land card from their graveyard onto the battlefield tapped under your control. It gains "If this land would leave the battlefield, exile it instead of putting it anywhere else."
//! Oracle: {10}, {T}, Sacrifice Realmbreaker: Search your library for any number of Praetor cards, put them onto the battlefield, then shuffle.
//! Set: MOM #263 — March of the Machine | Scryfall ID: 7b608134-cfc3-48bf-92d8-35d732fcde54 | Oracle ID: 77398866-eebb-4091-b566-7726f8194a59
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PRAETOR: Filter = Filter::HasSubtype(subtypes::creature::PRAETOR);

card!(
    index = index::REALMBREAKER_THE_INVASION_TREE,
    oracle_id = "77398866-eebb-4091-b566-7726f8194a59",
    scryfall_id = "7b608134-cfc3-48bf-92d8-35d732fcde54",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Realmbreaker, the Invasion Tree",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        activated!(
            cost!("{2}", TapSelf),
            &[
                Effect::Mill {
                    amount: Amount::Fixed(3),
                    target: PlayerRel::Chosen
                },
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Graveyard(PlayerRel::Chosen),
                    filter: &Filter::LAND,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::Battlefield { tapped: true },
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::ModifyEvent {
                        modifier: Modifier::ExileInsteadOfLeavingBattlefield,
                        duration: Duration::Indefinitely
                    }],
                    for_unchosen: &[]
                }
            ],
            target = Some(TargetSpec::AnyOpponent)
        ),
        activated!(
            cost!("{10}", TapSelf, SacrificeSelf),
            &[Effect::SearchLibraryUpTo {
                filter: &PRAETOR,
                count: Amount::CountOf {
                    filter: &PRAETOR,
                    zone: ZoneSel::LibraryYou
                },
                find: &Find::BATTLEFIELD
            }]
        ),
    ],
);
