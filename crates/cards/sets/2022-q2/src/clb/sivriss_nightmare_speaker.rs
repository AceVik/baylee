//! Sivriss, Nightmare Speaker — {3}{B} — Legendary Creature — Snake Cleric Warlock
//! Oracle: {T}, Sacrifice another creature or an artifact: For each opponent, you mill a card, then return that card from your graveyard to your hand unless that player pays 3 life. (To mill a card, put the top card of your library into your graveyard.)
//! Oracle: Choose a Background (You can have a Background as a second commander.)
//! Set: CLB #148 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 334bc010-5b60-4075-be12-0b36f41f32c6 | Oracle ID: ed15a3c4-110e-4f08-bf09-fabbf5b4eeb9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static FODDER: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Or(&[
        Filter::ARTIFACT,
        Filter::And(&[Filter::CREATURE, Filter::Another]),
    ]),
]);

card!(
    index = index::SIVRISS_NIGHTMARE_SPEAKER,
    oracle_id = "ed15a3c4-110e-4f08-bf09-fabbf5b4eeb9",
    scryfall_id = "334bc010-5b60-4075-be12-0b36f41f32c6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    partner = PartnerKind::ChooseABackground,
    partner = PartnerKind::ChooseABackground,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sivriss, Nightmare Speaker",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::SNAKE,
            subtypes::creature::CLERIC,
            subtypes::creature::WARLOCK
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!(TapSelf, Sacrifice(&FODDER)),
        &[Effect::RepeatEach {
            domain: RepeatDomain::EachOpponent,
            effects: &[Effect::CaptureAffected {
                first: &[Effect::Mill {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::You
                }],
                then: &[Effect::PlayerMayPayLifeOr {
                    player: PlayerRel::EventPlayer,
                    life: Amount::Fixed(3),
                    effect: &Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::InZone(ZoneRef::Graveyard),
                        min: 0,
                        max: Amount::Fixed(0),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::Hand,
                        then: &[],
                        for_unchosen: &[]
                    }
                }]
            }]
        }]
    ),],
);
