//! Vivien, Monsters' Advocate — {3}{G}{G} — Legendary Planeswalker — Vivien
//! Oracle: You may look at the top card of your library any time.
//! Oracle: You may cast creature spells from the top of your library.
//! Oracle: +1: Create a 3/3 green Beast creature token. Put your choice of a reach counter, a vigilance counter, or a trample counter on it.
//! Oracle: −2: When you next cast a creature spell this turn, search your library for a creature card with lesser mana value, put it onto the battlefield, then shuffle.
//! Set: IKO #175 — Ikoria: Lair of Behemoths | Scryfall ID: 504ebb84-7e7b-4119-a128-a9c183c5d9de | Oracle ID: 7256b03e-4fd5-4a0a-9b20-7b88870edfec
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BEFORE_IT: Amount = Amount::SaturatingSub {
    base: &Amount::EventManaValue,
    subtract: 1,
};

static NO_CARD: Filter = Filter::Not(&Filter::Any);

card!(
    index = index::VIVIEN_MONSTERS_ADVOCATE,
    oracle_id = "7256b03e-4fd5-4a0a-9b20-7b88870edfec",
    scryfall_id = "504ebb84-7e7b-4119-a128-a9c183c5d9de",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vivien, Monsters' Advocate",
        mana_cost = mana!("{3}{G}{G}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::VIVIEN],
        loyalty = Some(3),
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::LookAtLibraryTop),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::NONLAND]),
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::TopOfLibrary,
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Normal
            }
        ),
        loyalty!(
            1,
            &[Effect::CaptureAffected {
                first: &[Effect::CreateToken {
                    token: &generated_tokens::BEAST_3_3_GREEN
                }],
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[Effect::PutCounterChoice {
                        target: TargetSpec::EventObject,
                        choices: &[
                            CounterKind::Reach,
                            CounterKind::Vigilance,
                            CounterKind::Trample
                        ],
                        amount: Amount::Fixed(1)
                    }]
                }]
            }]
        ),
        loyalty!(
            -2,
            &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::SpellCast(&Filter::YOUR_CREATURE),
                    watch: TriggerRemember::None,
                    duration: DelayedDuration::OneShotThisTurn
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[Effect::IfCondition {
                    condition: Condition::AmountAtLeast(Amount::EventManaValue, 1),
                    then: &[Effect::SearchLibraryOf {
                        library: PlayerRel::You,
                        owner_searches: false,
                        filter: &Filter::CREATURE,
                        mana_value: Some(ManaValueBound {
                            cmp: ManaValueCmp::AtMost,
                            amount: BEFORE_IT
                        }),
                        finds: &[Find::BATTLEFIELD],
                        optional: false
                    }],
                    // Nothing is lesser than zero: the search fails, the shuffle stays.
                    otherwise: &[Effect::SearchLibraryOf {
                        library: PlayerRel::You,
                        owner_searches: false,
                        filter: &NO_CARD,
                        mana_value: None,
                        finds: &[Find::BATTLEFIELD],
                        optional: false
                    }]
                }]
            }]
        ),
    ],
);
