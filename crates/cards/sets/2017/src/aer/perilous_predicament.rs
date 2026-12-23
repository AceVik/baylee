//! Perilous Predicament — {4}{B} — Instant
//! Oracle: Each opponent sacrifices an artifact creature and a nonartifact creature of their choice.
//! Set: AER #68 — Aether Revolt | Scryfall ID: f0edc708-0c76-4fcd-a175-d9c6f1ca3ac1 | Oracle ID: 169728d6-7820-4a6d-a815-70714ad3e887
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NONARTIFACT_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::LacksType(TypeSet::ARTIFACT)]);
static ARTIFACT_CREATURE: Filter = Filter::And(&[Filter::ARTIFACT, Filter::CREATURE]);

/// Both of them, chosen before anybody's creature is sacrificed.
static ONE_OF_EACH: GroupChoice = GroupChoice {
    players: PlayerRel::EachOpponent,
    you_choose: false,
    from_you: false,
    picks: &[
        GroupPick::one(&ARTIFACT_CREATURE),
        GroupPick::one(&NONARTIFACT_CREATURE),
    ],
    falls_on: FallsOn::Chosen,
    fate: Fate::Sacrifice,
};

card!(
    index = index::PERILOUS_PREDICAMENT,
    oracle_id = "169728d6-7820-4a6d-a815-70714ad3e887",
    scryfall_id = "f0edc708-0c76-4fcd-a175-d9c6f1ca3ac1",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Perilous Predicament",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[Effect::ChooseThenAllAtOnce(&ONE_OF_EACH)]),],
);
