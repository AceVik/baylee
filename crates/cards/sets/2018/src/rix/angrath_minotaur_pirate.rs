//! Angrath, Minotaur Pirate — {4}{B}{R} — Legendary Planeswalker — Angrath
//! Oracle: +2: Angrath deals 1 damage to target opponent or planeswalker and each creature that player or that planeswalker's controller controls.
//! Oracle: −3: Return target Pirate card from your graveyard to the battlefield.
//! Oracle: −11: Destroy all creatures target opponent controls. Angrath deals damage to that player equal to their total power.
//! Set: RIX #201 — Rivals of Ixalan | Scryfall ID: f17103dd-f31b-4f6e-b2ea-4ea91815bdd6 | Oracle ID: 2737a78c-77ed-4bd0-ac0d-39ca2d816e83
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURE_OF_THAT_PLAYER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledBy(PlayerRel::TargetPlayerOrController),
]);

static CREATURE_OF_TARGET_OPPONENT: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);

static PIRATE_CARD: Filter = Filter::HasSubtype(subtypes::creature::PIRATE);

card!(
    index = index::ANGRATH_MINOTAUR_PIRATE,
    oracle_id = "2737a78c-77ed-4bd0-ac0d-39ca2d816e83",
    scryfall_id = "f17103dd-f31b-4f6e-b2ea-4ea91815bdd6",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Angrath, Minotaur Pirate",
        mana_cost = mana!("{4}{B}{R}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::ANGRATH],
        loyalty = Some(5),
    ),],
    abilities = &[
        loyalty!(
            2,
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(1),
                    target: TargetSpec::OpponentOrObject(&Filter::PLANESWALKER)
                },
                Effect::DealDamageEach {
                    amount: Amount::Fixed(1),
                    filter: &CREATURE_OF_THAT_PLAYER
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::OpponentOrObject(
                &Filter::PLANESWALKER
            )))
        ),
        loyalty!(
            -3,
            &[Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&PIRATE_CARD, PlayerRel::You),
                owner_control: false,
                counters: None
            }],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &PIRATE_CARD,
                PlayerRel::You
            )))
        ),
        loyalty!(
            -11,
            // Their power is read before they are gone.
            &[Effect::CaptureMatching {
                filter: &CREATURE_OF_TARGET_OPPONENT,
                then: &[
                    Effect::destroy_all(&CREATURE_OF_TARGET_OPPONENT),
                    Effect::DealDamage {
                        amount: Amount::RememberedPower,
                        target: TargetSpec::Player(PlayerRel::Chosen)
                    }
                ]
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
    ],
);
