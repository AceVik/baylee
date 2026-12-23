//! Wildfire Devils — {3}{R} — Creature — Devil
//! Oracle: When this creature enters and at the beginning of your upkeep, choose a player at random. That player exiles an instant or sorcery card from their graveyard. Copy that card. You may cast the copy without paying its mana cost.
//! Set: C21 #183 — Commander 2021 | Scryfall ID: f2181ef5-963a-4e3b-805d-b3a04f4bef5e | Oracle ID: b446b485-c10b-4175-bb49-16ac2f9e7718
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHOSEN_CARD: PlaySource = PlaySource::Subject(TargetSpec::EventObject);

static A_RANDOM_PLAYERS_SPELL: &[Effect] = &[
    Effect::ChoosePlayerAtRandom {
        among: PlayerRel::EachPlayer,
    },
    Effect::ChooseCard {
        chooser: PlayerRel::Chosen,
        zone: ChooseZone::Graveyard(PlayerRel::Chosen),
        filter: &Filter::INSTANT_OR_SORCERY,
        min: 1,
        max: Amount::Fixed(1),
        movement: ChooseMove::Exile,
        then: &[Effect::Play {
            source: CHOSEN_CARD,
            filter: &Filter::Any,
            controller: PlayerRel::You,
            count: PlayCount::One,
            cost: PlayCostMode::WithoutPayingManaCost,
            cast_only: true,
            copy: true,
            exile_instead_of_graveyard: false,
            optional: true,
        }],
    },
];

card!(
    index = index::WILDFIRE_DEVILS,
    oracle_id = "b446b485-c10b-4175-bb49-16ac2f9e7718",
    scryfall_id = "f2181ef5-963a-4e3b-805d-b3a04f4bef5e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wildfire Devils",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DEVIL],
        power = Some(4),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, A_RANDOM_PLAYERS_SPELL),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            A_RANDOM_PLAYERS_SPELL
        ),
    ],
);
