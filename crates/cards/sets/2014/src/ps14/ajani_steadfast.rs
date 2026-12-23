//! Ajani Steadfast — {3}{W} — Legendary Planeswalker — Ajani
//! Oracle: +1: Until end of turn, up to one target creature gets +1/+1 and gains first strike, vigilance, and lifelink.
//! Oracle: −2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other planeswalker you control.
//! Oracle: −7: You get an emblem with "If a source would deal damage to you or a planeswalker you control, prevent all but 1 of that damage."
//! Set: CMM #813 — Commander Masters | Scryfall ID: 51825d35-cdb2-40fa-ab89-1625161b04af | Oracle ID: 90249526-1875-450a-882d-bf6f6bfd37a6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_PLANESWALKER: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);

static YOUR_OTHER_PLANESWALKER: Filter = Filter::And(&[
    Filter::PLANESWALKER,
    Filter::ControlledByYou,
    Filter::Another,
]);

card!(
    index = index::AJANI_STEADFAST,
    oracle_id = "90249526-1875-450a-882d-bf6f6bfd37a6",
    scryfall_id = "51825d35-cdb2-40fa-ab89-1625161b04af",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ajani Steadfast",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::AJANI],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[Effect::PumpTarget {
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::FIRST_STRIKE
                    .union(KeywordSet::VIGILANCE)
                    .union(KeywordSet::LIFELINK),
                duration: Duration::UntilEndOfTurn
            }],
            targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 1))
        ),
        loyalty!(
            -2,
            &[
                Effect::AddCounterFilter {
                    filter: &Filter::YOUR_CREATURE,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                },
                Effect::AddCounterFilter {
                    filter: &YOUR_OTHER_PLANESWALKER,
                    kind: CounterKind::Loyalty,
                    amount: Amount::Fixed(1)
                }
            ]
        ),
        loyalty!(
            -7,
            // One recipient of one source at a time, so the two never meet.
            &[Effect::CreateEmblem {
                abilities: &[
                    static_ability!(
                        Filter::Any,
                        Modifier::PreventAllButOneDamage {
                            sources: &Filter::Any,
                            recipients: DamageRecipients::Players(PlayerRel::You),
                            combat: None
                        }
                    ),
                    static_ability!(
                        Filter::Any,
                        Modifier::PreventAllButOneDamage {
                            sources: &Filter::Any,
                            recipients: DamageRecipients::Permanents(&YOUR_PLANESWALKER),
                            combat: None
                        }
                    )
                ]
            }]
        ),
    ],
);
