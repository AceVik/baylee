//! Wrexial, the Risen Deep — {3}{U}{U}{B} — Legendary Creature — Kraken
//! Oracle: Islandwalk, swampwalk (This creature can't be blocked as long as defending player controls an Island or a Swamp.)
//! Oracle: Whenever Wrexial deals combat damage to a player, you may cast target instant or sorcery card from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.
//! Set: NCC #359 — New Capenna Commander | Scryfall ID: c96b11ad-67fd-4a2b-89ea-e9df9c50731e | Oracle ID: fd36cc16-d3d9-4c9d-9d28-bbe7e5459d75
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WREXIAL_THE_RISEN_DEEP,
    oracle_id = "fd36cc16-d3d9-4c9d-9d28-bbe7e5459d75",
    scryfall_id = "c96b11ad-67fd-4a2b-89ea-e9df9c50731e",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::ISLANDWALK.union(KeywordSet::SWAMPWALK),
    faces = &[face!(
        name = "Wrexial, the Risen Deep",
        mana_cost = mana!("{3}{U}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::KRAKEN],
        power = Some(5),
        toughness = Some(8),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[Effect::Play {
            source: PlaySource::Subject(TargetSpec::CardInGraveyard(
                &Filter::INSTANT_OR_SORCERY,
                PlayerRel::DamagedPlayer
            )),
            filter: &Filter::Any,
            controller: PlayerRel::You,
            count: PlayCount::One,
            cost: PlayCostMode::WithoutPayingManaCost,
            cast_only: true,
            copy: false,
            exile_instead_of_graveyard: true,
            optional: true
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::INSTANT_OR_SORCERY,
            PlayerRel::DamagedPlayer
        )))
    ),],
);
