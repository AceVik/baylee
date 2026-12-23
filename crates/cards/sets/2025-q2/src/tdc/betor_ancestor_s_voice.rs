//! Betor, Ancestor's Voice — {2}{W}{B}{G} — Legendary Creature — Spirit Dragon
//! Oracle: Flying, lifelink
//! Oracle: At the beginning of your end step, put a number of +1/+1 counters on up to one other target creature you control equal to the amount of life you gained this turn. Return up to one target creature card with mana value less than or equal to the amount of life you lost this turn from your graveyard to the battlefield.
//! Set: TDC #1 — Tarkir: Dragonstorm Commander | Scryfall ID: 2e261489-8dde-4594-8868-69f432f03d03 | Oracle ID: 990b5e12-6e04-4832-9d64-87278f12cbda
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_CREATURE_OF_YOURS: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

static CREATURE_WITHIN_LIFE_LOST: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CmcAtMostAmount(&Amount::LifeLostThisTurn(PlayerRel::You)),
]);

card!(
    index = index::BETOR_ANCESTOR_S_VOICE,
    oracle_id = "990b5e12-6e04-4832-9d64-87278f12cbda",
    scryfall_id = "2e261489-8dde-4594-8868-69f432f03d03",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::LIFELINK),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Betor, Ancestor's Voice",
        mana_cost = mana!("{2}{W}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SPIRIT, subtypes::creature::DRAGON],
        power = Some(3),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You
        },
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::LifeGainedThisTurn(PlayerRel::You)
            },
            Effect::WithSecondTarget(&[Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&CREATURE_WITHIN_LIFE_LOST, PlayerRel::You),
                owner_control: false,
                counters: None
            }])
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(
            &OTHER_CREATURE_OF_YOURS
        ))),
        second_targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
            &CREATURE_WITHIN_LIFE_LOST,
            PlayerRel::You
        )))
    ),],
);
