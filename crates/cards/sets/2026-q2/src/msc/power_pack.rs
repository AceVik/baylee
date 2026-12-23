//! Power Pack — {1}{R}{G}{W}{U} — Legendary Creature — Human Hero
//! Oracle: Flying, vigilance, trample, haste
//! Oracle: Whenever Power Pack deals combat damage to a player, exile target instant or sorcery card from your graveyard chosen at random. At the beginning of your next upkeep, you may cast that card without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
//! Set: MSC #90 — Marvel Super Heroes Commander | Scryfall ID: 04f8aa71-f27b-48b3-9146-b9e785555428 | Oracle ID: 3d5c98ff-fcf1-42bd-9533-2648791a4f45
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EVASION: KeywordSet = KeywordSet::FLYING
    .union(KeywordSet::VIGILANCE)
    .union(KeywordSet::TRAMPLE)
    .union(KeywordSet::HASTE);

const SPELL_CARD: TargetSpec =
    TargetSpec::CardInGraveyard(&Filter::INSTANT_OR_SORCERY, PlayerRel::You);

card!(
    index = index::POWER_PACK,
    oracle_id = "3d5c98ff-fcf1-42bd-9533-2648791a4f45",
    scryfall_id = "04f8aa71-f27b-48b3-9146-b9e785555428",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Red, Color::Green]),
    keywords = EVASION,
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Power Pack",
        mana_cost = mana!("{1}{R}{G}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::HERO],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[
            Effect::exile(SPELL_CARD),
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::Upkeep,
                    whose: Some(PlayerRel::You),
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::FirstTarget,
                effects: &[Effect::Play {
                    source: PlaySource::Subject(TargetSpec::EventObject),
                    filter: &Filter::Any,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: true,
                    optional: true
                }]
            }
        ],
        targets = Some(TargetReq::one(SPELL_CARD).chosen_at_random())
    ),],
);
