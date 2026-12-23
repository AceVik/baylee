//! Delver of Secrets // Insectile Aberration — {U} — Creature — Human Wizard // Creature — Human Insect
//! Oracle: At the beginning of your upkeep, look at the top card of your library. You may reveal that card. If an instant or sorcery card is revealed this way, transform this creature.
//! Oracle: Flying
//! Set: INR #60 — Innistrad Remastered | Scryfall ID: 6904ea20-e504-47da-95a0-08739fdde260 | Oracle ID: edd531b9-f615-4399-8c8c-1c5e18c4acbf
//! Face: Delver of Secrets — {U} — Creature — Human Wizard
//! Face: Insectile Aberration —  — Creature — Human Insect
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DELVER_OF_SECRETS,
    oracle_id = "edd531b9-f615-4399-8c8c-1c5e18c4acbf",
    scryfall_id = "6904ea20-e504-47da-95a0-08739fdde260",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Delver of Secrets",
            mana_cost = mana!("{U}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
            power = Some(1),
            toughness = Some(1),
            abilities = &[triggered!(
                Trigger::StepBegin {
                    step: StepKind::Upkeep,
                    whose: PlayerRel::You
                },
                &[Effect::PeekAndReveal {
                    library: PlayerRel::You,
                    count: Amount::Fixed(1),
                    reveal_all: false,
                    reveal_chosen: true,
                    filter: &Filter::INSTANT_OR_SORCERY,
                    min_pick: 0,
                    max_pick: 1,
                    picked: PeekPickDest::StayOnTop,
                    rest: PeekRestDest::StayInOrder,
                    if_picked: &[Effect::TransformSource]
                }]
            )]
        ),
        face!(
            name = "Insectile Aberration",
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::INSECT],
            power = Some(3),
            toughness = Some(2),
            color_indicator = ColorSet::from_slice(&[Color::Blue]),
            castable_from_hand = false,
            keywords = KeywordSet::FLYING
        )
    ],
);
