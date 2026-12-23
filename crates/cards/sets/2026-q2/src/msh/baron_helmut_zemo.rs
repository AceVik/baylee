//! Baron Helmut Zemo — {B}{B}{B} — Legendary Creature — Human Noble Villain
//! Oracle: Whenever you cast a black spell from your hand, Baron Helmut Zemo connives.
//! Oracle: Boast — Exile any number of black cards from your graveyard with fifteen or more black mana symbols among their mana costs: Copy those exiled cards. You may cast up to three of the copies without paying their mana costs. (Activate only if this creature attacked this turn and only once each turn.)
//! Set: MSH #87 — Marvel Super Heroes | Scryfall ID: c2aadc25-7755-4bc8-a8af-b01d27eec364 | Oracle ID: 0fe6c042-1182-4392-8938-fee36149d74f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLACK: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Black]));
static BLACK_SPELL_FROM_HAND: Filter = Filter::And(&[
    Filter::HasColor(ColorSet::from_slice(&[Color::Black])),
    Filter::CastFromHand,
    Filter::ControlledByYou,
]);

card!(
    index = index::BARON_HELMUT_ZEMO,
    oracle_id = "0fe6c042-1182-4392-8938-fee36149d74f",
    scryfall_id = "c2aadc25-7755-4bc8-a8af-b01d27eec364",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Baron Helmut Zemo",
        mana_cost = mana!("{B}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::NOBLE,
            subtypes::creature::VILLAIN
        ],
        power = Some(3),
        toughness = Some(3)
    )],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&BLACK_SPELL_FROM_HAND),
            &[Effect::Connive {
                amount: Amount::Fixed(1)
            }]
        ),
        activated!(
            cost!(ExileForSymbols {
                filter: &BLACK,
                color: Color::Black,
                least: 15
            }),
            &[Effect::Play {
                source: PlaySource::ExiledForCost,
                filter: &Filter::Any,
                controller: PlayerRel::You,
                count: PlayCount::UpTo(3),
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: true,
                copy: true,
                exile_instead_of_graveyard: false,
                optional: true
            }],
            limit = ActivationLimit::Boast
        )
    ],
);
