//! Winter, Misanthropic Guide — {1}{B}{R}{G} — Legendary Creature — Human Warlock
//! Oracle: Ward {2}
//! Oracle: At the beginning of your upkeep, each player draws two cards.
//! Oracle: Delirium — As long as there are four or more card types among cards in your graveyard, each opponent's maximum hand size is equal to seven minus the number of those card types.
//! Set: DSK #240 — Duskmourn: House of Horror | Scryfall ID: e9b81421-44cb-440f-a6ac-3ddf620f1989 | Oracle ID: 5a9baafb-bffd-4e28-bbe1-b4154cd86bf3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WINTER_MISANTHROPIC_GUIDE,
    oracle_id = "5a9baafb-bffd-4e28-bbe1-b4154cd86bf3",
    scryfall_id = "e9b81421-44cb-440f-a6ac-3ddf620f1989",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Winter, Misanthropic Guide",
        mana_cost = mana!("{1}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARLOCK],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 2 },
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::DrawCardsFor {
                amount: Amount::Fixed(2),
                who: PlayerRel::EachPlayer
            }]
        ),
        static_ability!(
            Filter::Any,
            Modifier::MaxHandSize {
                who: PlayerRel::EachOpponent,
                change: HandSizeChange::Set(PtCount::Complement {
                    from: 7,
                    count: &PtCount::Of(&Amount::DistinctCardTypesInZone {
                        zone: ZoneSel::GraveyardYou,
                        filter: &Filter::Any
                    })
                })
            },
            condition = Some(Condition::GraveyardTypesAtLeast(4))
        ),
    ],
);
