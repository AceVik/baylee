//! Split the Spoils — {2}{G} — Sorcery
//! Oracle: Exile up to five target permanent cards from your graveyard and separate them into two piles. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard. (Piles can be empty.)
//! Set: CLB #257 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 55893f8b-0fea-40a5-b96d-954c99938810 | Oracle ID: 48ad5bd6-9568-4813-be29-99aef8b9327a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static PERMANENT_CARD: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);

const SPOILS: TargetSpec = TargetSpec::CardInGraveyard(&PERMANENT_CARD, PlayerRel::You);

/// Moves the whole pile at hand, asking nothing.
const fn pile_to(destination: ChooseMove) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Found,
        filter: &Filter::Any,
        min: 0,
        max: Amount::Fixed(0),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: destination,
        then: &[],
        for_unchosen: &[],
    }
}

card!(
    index = index::SPLIT_THE_SPOILS,
    oracle_id = "48ad5bd6-9568-4813-be29-99aef8b9327a",
    scryfall_id = "55893f8b-0fea-40a5-b96d-954c99938810",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Split the Spoils",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::exile(SPOILS)],
            then: &[Effect::SeparateIntoTwoPiles {
                separator: PlayerRel::You,
                pile_chooser: PlayerRel::Opponent,
                zone: ZoneSel::ExileAll,
                filter: &Filter::IsRemembered,
                only_found: false,
                chosen_pile: &[pile_to(ChooseMove::Hand)],
                unchosen_pile: &[pile_to(ChooseMove::Graveyard)]
            }]
        }],
        targets = Some(TargetReq::up_to(SPOILS, 5))
    ),],
);
