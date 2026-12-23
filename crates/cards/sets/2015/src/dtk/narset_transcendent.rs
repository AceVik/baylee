//! Narset Transcendent — {2}{W}{U} — Legendary Planeswalker — Narset
//! Oracle: +1: Look at the top card of your library. If it's a noncreature, nonland card, you may reveal it and put it into your hand.
//! Oracle: −2: When you next cast an instant or sorcery spell from your hand this turn, it gains rebound. (Exile the spell as it resolves. At the beginning of your next upkeep, you may cast that card from exile without paying its mana cost.)
//! Oracle: −9: You get an emblem with "Your opponents can't cast noncreature spells."
//! Set: DTK #225 — Dragons of Tarkir | Scryfall ID: 4816d092-e34b-4397-8599-43d8e85a8f39 | Oracle ID: e1de0c94-0ecc-425a-9b92-27c2745d07e7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NONCREATURE_NONLAND: Filter = Filter::And(&[Filter::NONCREATURE, Filter::NONLAND]);

static CAST_FROM_YOUR_HAND: Filter = Filter::And(&[
    Filter::INSTANT_OR_SORCERY,
    Filter::CastFromHand,
    Filter::ControlledByYou,
]);

card!(
    index = index::NARSET_TRANSCENDENT,
    oracle_id = "e1de0c94-0ecc-425a-9b92-27c2745d07e7",
    scryfall_id = "4816d092-e34b-4397-8599-43d8e85a8f39",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Narset Transcendent",
        mana_cost = mana!("{2}{W}{U}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::NARSET],
        loyalty = Some(6),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(1),
                reveal_all: false,
                reveal_chosen: true,
                filter: &NONCREATURE_NONLAND,
                min_pick: 0,
                max_pick: 1,
                picked: PeekPickDest::Hand,
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }]
        ),
        loyalty!(
            -2,
            &[Effect::WhenNextSpellCastThisTurn {
                filter: &CAST_FROM_YOUR_HAND,
                effects: &[Effect::ModifyEvent {
                    modifier: Modifier::AddKeyword(KeywordSet::REBOUND),
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        ),
        loyalty!(
            -9,
            &[Effect::CreateEmblem {
                abilities: &[static_ability!(
                    Filter::Any,
                    Modifier::OpponentsCantCast(&Filter::NONCREATURE)
                )]
            }]
        ),
    ],
);
