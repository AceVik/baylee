//! Thought Prison — {5} — Artifact
//! Oracle: Imprint — When this artifact enters, you may have target player reveal their hand. If you do, choose a nonland card from it and exile that card.
//! Oracle: Whenever a player casts a spell that shares a color or mana value with the exiled card, this artifact deals 2 damage to that player.
//! Set: MRD #261 — Mirrodin | Scryfall ID: 409087ef-8232-489c-8b98-b601bb0a47a4 | Oracle ID: da1ea03f-747f-46c9-8ff5-7e85996df804
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "A spell that shares a color or mana value with the exiled card."
static ALIKE: Filter = Filter::Or(&[
    Filter::Shares(Shared::Color, SharedWith::ExiledWithSource),
    Filter::Shares(Shared::ManaValue, SharedWith::ExiledWithSource),
]);

card!(
    index = index::THOUGHT_PRISON,
    oracle_id = "da1ea03f-747f-46c9-8ff5-7e85996df804",
    scryfall_id = "409087ef-8232-489c-8b98-b601bb0a47a4",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Thought Prison",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[
                    Effect::RevealHand {
                        who: PlayerRel::Chosen
                    },
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Hand(PlayerRel::Chosen),
                        filter: &Filter::NONLAND,
                        min: 1,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::ExileLinked,
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[]
                    }
                ]
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::SpellCast(&ALIKE),
            &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::Player(PlayerRel::EventPlayer)
            }]
        ),
    ],
);
