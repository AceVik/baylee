//! Diluvian Primordial — {5}{U}{U} — Creature — Avatar
//! Oracle: Flying
//! Oracle: When this creature enters, for each opponent, you may cast up to one target instant or sorcery card from that player's graveyard without paying its mana cost. If a spell cast this way would be put into a graveyard, exile it instead.
//! Set: OTC #96 — Outlaws of Thunder Junction Commander | Scryfall ID: eb14cd77-d37e-4849-816f-cd36e2a37765 | Oracle ID: f21ce158-2925-4658-ab7b-b73718d31965
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DILUVIAN_PRIMORDIAL,
    oracle_id = "f21ce158-2925-4658-ab7b-b73718d31965",
    scryfall_id = "eb14cd77-d37e-4849-816f-cd36e2a37765",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Diluvian Primordial",
        mana_cost = mana!("{5}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::AVATAR],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::Play {
            source: PlaySource::Subject(TargetSpec::CardInGraveyard(
                &Filter::INSTANT_OR_SORCERY,
                PlayerRel::Opponent
            )),
            filter: &Filter::Any,
            controller: PlayerRel::You,
            count: PlayCount::All,
            cost: PlayCostMode::WithoutPayingManaCost,
            cast_only: true,
            copy: false,
            exile_instead_of_graveyard: true,
            optional: true
        }],
        targets = Some(
            TargetReq::up_to_one(TargetSpec::CardInGraveyard(
                &Filter::INSTANT_OR_SORCERY,
                PlayerRel::Opponent
            ))
            .with_constraint(TargetConstraint::OnePerPlayer)
        )
    ),],
);
