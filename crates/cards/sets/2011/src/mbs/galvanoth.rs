//! Galvanoth — {3}{R}{R} — Creature — Beast
//! Oracle: At the beginning of your upkeep, you may look at the top card of your library. You may cast it without paying its mana cost if it's an instant or sorcery spell.
//! Set: DDJ #10 — Duel Decks: Izzet vs. Golgari | Scryfall ID: 23f2e251-1a90-433e-b63a-1a361f5dc6b3 | Oracle ID: 0b4fa1ba-9597-4db1-a77c-975ed839f57f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GALVANOTH,
    oracle_id = "0b4fa1ba-9597-4db1-a77c-975ed839f57f",
    scryfall_id = "23f2e251-1a90-433e-b63a-1a361f5dc6b3",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Galvanoth",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BEAST],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::MayDo {
            effects: &[
                Effect::LookAtTopOf {
                    player: PlayerRel::You,
                    count: 1
                },
                Effect::Play {
                    source: PlaySource::Zone {
                        zone: ZoneRef::Library,
                        owner: PlayerRel::You
                    },
                    filter: &Filter::INSTANT_OR_SORCERY,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }
            ]
        }]
    ),],
);
