//! Nico Minoru, Runaway as rules revision 9 holds it: a card cast from another
//! player's hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::NICO_MINORU_RUNAWAY,
    oracle_id = "5303b3f6-970c-47d8-977e-2d6679206ba5",
    scryfall_id = "89c21b09-8869-4d94-bf29-29c8d1c69d4f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Nico Minoru, Runaway",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::WARLOCK,
            subtypes::creature::HERO
        ],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&TRIGGER1),
            &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::Player(PlayerRel::Opponent)
            }]
        ),
        activated!(
            cost!("{2}{R}", TapSelf, Discard(&Filter::Any)),
            &[Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::NONLAND,
                count: Amount::Fixed(1),
                max_revealed: None,
                exile_while_revealing: true,
                found: RevealUntilFound::Exile,
                rest: RevealUntilRest::Exile,
                then: &[Effect::Play {
                    source: PlaySource::Subject(TargetSpec::EventObject),
                    filter: &Filter::Any,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }]
            }]
        ),
    ],
);
