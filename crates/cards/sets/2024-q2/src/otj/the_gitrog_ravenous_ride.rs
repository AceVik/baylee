//! The Gitrog, Ravenous Ride — {3}{B}{G} — Legendary Creature — Frog Horror Mount
//! Oracle: Trample, haste
//! Oracle: Whenever The Gitrog deals combat damage to a player, you may sacrifice a creature that saddled it this turn. If you do, draw X cards, then put up to X land cards from your hand onto the battlefield tapped, where X is the sacrificed creature's power.
//! Oracle: Saddle 1
//! Set: OTJ #206 — Outlaws of Thunder Junction | Scryfall ID: 82512813-8618-483b-a7f0-e6a611d9d487 | Oracle ID: 7739311a-682b-48a6-8db2-c07f44141751
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ITS_RIDER: Filter =
    Filter::And(&[Filter::YOUR_CREATURE, Filter::TappedToPayForSourceThisTurn]);

card!(
    index = index::THE_GITROG_RAVENOUS_RIDE,
    oracle_id = "7739311a-682b-48a6-8db2-c07f44141751",
    scryfall_id = "82512813-8618-483b-a7f0-e6a611d9d487",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRAMPLE.union(KeywordSet::HASTE),
    faces = &[face!(
        name = "The Gitrog, Ravenous Ride",
        mana_cost = mana!("{3}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::FROG,
            subtypes::creature::HORROR,
            subtypes::creature::MOUNT
        ],
        power = Some(6),
        toughness = Some(5),
    ),],
    abilities = &[
        saddle!(1),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                cost: &CostPart::Sacrifice(&ITS_RIDER),
                effect: &Effect::Sequence(&[
                    Effect::DrawCards {
                        amount: Amount::SacrificedPower
                    },
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Hand(PlayerRel::You),
                        filter: &Filter::LAND,
                        min: 0,
                        max: Amount::SacrificedPower,
                        reveal_chosen: false,
                        movement: ChooseMove::Battlefield { tapped: true },
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[]
                    }
                ])
            }]
        ),
    ],
);
