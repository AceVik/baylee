//! Glorious Purpose — {1}{U} — Enchantment — Plan
//! Oracle: Whenever a creature you control connives, put a +1/+1 counter on that creature and a plan counter on this enchantment.
//! Oracle: When the sixth plan counter is put on this enchantment, sacrifice it. If you do, exile the top four cards of your library. You may cast any number of spells from among them without paying their mana costs. Put the rest into your hand.
//! Set: MSC #31 — Marvel Super Heroes Commander | Scryfall ID: d78f2105-030f-4951-aa02-0d4db3d34f59 | Oracle ID: 182baad0-ec6e-4e93-9dfc-7c80b37005de
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GLORIOUS_PURPOSE,
    oracle_id = "182baad0-ec6e-4e93-9dfc-7c80b37005de",
    scryfall_id = "d78f2105-030f-4951-aa02-0d4db3d34f59",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Glorious Purpose",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::PLAN],
    ),],
    abilities = &[
        triggered!(
            Trigger::Performs {
                action: KeywordAction::Connive,
                who: PlayerRel::EachPlayer,
                filter: &Filter::YOUR_CREATURE
            },
            &[
                Effect::AddCounterFilter {
                    filter: &Filter::Reference,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                },
                Effect::AddCounterSource {
                    kind: counters::PLAN,
                    amount: Amount::Fixed(1)
                }
            ]
        ),
        triggered!(
            Trigger::CountersReach {
                kind: counters::PLAN,
                n: 6
            },
            &[Effect::SacrificeSelfThen {
                then: &[Effect::CaptureAffected {
                    first: &[Effect::ExileTop {
                        who: PlayerRel::You,
                        count: Amount::Fixed(4)
                    }],
                    then: &[
                        Effect::Play {
                            source: PlaySource::Remembered,
                            filter: &Filter::Any,
                            controller: PlayerRel::You,
                            count: PlayCount::All,
                            cost: PlayCostMode::WithoutPayingManaCost,
                            cast_only: true,
                            copy: false,
                            exile_instead_of_graveyard: false,
                            optional: true
                        },
                        Effect::MoveRemembered(ChooseMove::Hand)
                    ]
                }]
            }]
        ),
    ],
);
