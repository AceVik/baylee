//! Runo Stromkirk // Krothuss, Lord of the Deep — {1}{U}{B} — Legendary Creature — Vampire Cleric // Legendary Creature — Kraken Horror
//! Oracle: Flying
//! Oracle: When Runo enters, put up to one target creature card from your graveyard on top of your library.
//! Oracle: At the beginning of your upkeep, look at the top card of your library. You may reveal that card. If a creature card with mana value 6 or greater is revealed this way, transform Runo.
//! Oracle: Flying
//! Oracle: Whenever Krothuss attacks, create a tapped and attacking token that's a copy of another target attacking creature. If that creature is a Kraken, Leviathan, Octopus, or Serpent, create two of those tokens instead.
//! Set: VOW #246 — Innistrad: Crimson Vow | Scryfall ID: f6c0fca5-b759-4543-95e2-8d712aae5281 | Oracle ID: 70d7d1a7-9d39-44ec-a4ea-a70ffa453d23
//! Face: Runo Stromkirk — {1}{U}{B} — Legendary Creature — Vampire Cleric
//! Face: Krothuss, Lord of the Deep —  — Legendary Creature — Kraken Horror
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static MIGHTY: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtLeast(6)]);

static ANOTHER_ATTACKER: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Attacking, Filter::Another]);

static SEA_MONSTER: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::creature::KRAKEN),
    Filter::HasSubtype(subtypes::creature::LEVIATHAN),
    Filter::HasSubtype(subtypes::creature::OCTOPUS),
    Filter::HasSubtype(subtypes::creature::SERPENT),
]);

static ONE_COPY: Effect = Effect::CreateTokenCopy {
    target: TargetSpec::Object(&ANOTHER_ATTACKER),
    controller: PlayerRel::You,
    amount: Amount::Fixed(1),
    mods: &[],
    tapped: true,
    attacking: true,
    haste_until_eot: false,
    cleanup: CopyCleanup::None,
};

static TWO_COPIES: Effect = Effect::CreateTokenCopy {
    target: TargetSpec::Object(&ANOTHER_ATTACKER),
    controller: PlayerRel::You,
    amount: Amount::Fixed(2),
    mods: &[],
    tapped: true,
    attacking: true,
    haste_until_eot: false,
    cleanup: CopyCleanup::None,
};

card!(
    index = index::RUNO_STROMKIRK,
    oracle_id = "70d7d1a7-9d39-44ec-a4ea-a70ffa453d23",
    scryfall_id = "f6c0fca5-b759-4543-95e2-8d712aae5281",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Runo Stromkirk",
            mana_cost = mana!("{1}{U}{B}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::CLERIC],
            power = Some(1),
            toughness = Some(4),
            keywords = KeywordSet::FLYING,
            abilities = &[
                triggered!(
                    Trigger::ETB,
                    &[Effect::GraveyardToTop {
                        target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You)
                    }],
                    targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
                        &Filter::CREATURE,
                        PlayerRel::You
                    )))
                ),
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::Upkeep,
                        whose: PlayerRel::You
                    },
                    &[Effect::PeekAndReveal {
                        library: PlayerRel::You,
                        count: Amount::Fixed(1),
                        reveal_all: false,
                        reveal_chosen: true,
                        filter: &Filter::Any,
                        min_pick: 0,
                        max_pick: 1,
                        picked: PeekPickDest::StayOnTop,
                        rest: PeekRestDest::StayInOrder,
                        if_picked: &[Effect::IfEventObjectMatches {
                            filter: &MIGHTY,
                            then: &[Effect::TransformSource]
                        }]
                    }]
                ),
            ],
        ),
        face!(
            name = "Krothuss, Lord of the Deep",
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::KRAKEN, subtypes::creature::HORROR],
            power = Some(3),
            toughness = Some(5),
            castable_from_hand = false,
            keywords = KeywordSet::FLYING,
            abilities = &[triggered!(
                Trigger::Attacks(&Filter::This),
                &[Effect::IfTargetMatchesElse {
                    filter: &SEA_MONSTER,
                    then: &[TWO_COPIES],
                    otherwise: &[ONE_COPY]
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&ANOTHER_ATTACKER)))
            ),],
        ),
    ],
);
