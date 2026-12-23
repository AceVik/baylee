//! Kardur's Vicious Return — {2}{B}{R} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I — You may sacrifice a creature. When you do, this Saga deals 3 damage to any target.
//! Oracle: II — Each player discards a card.
//! Oracle: III — Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on it. It gains haste until your next turn.
//! Set: KHM #217 — Kaldheim | Scryfall ID: 233e4774-e701-42d9-aa25-e7e06c14e43d | Oracle ID: 6ca1d5ca-cc97-4783-9c0a-f47097f35ba8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KARDUR_S_VICIOUS_RETURN,
    oracle_id = "6ca1d5ca-cc97-4783-9c0a-f47097f35ba8",
    scryfall_id = "233e4774-e701-42d9-aa25-e7e06c14e43d",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kardur's Vicious Return",
        mana_cost = mana!("{2}{B}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                cost: &CostPart::Sacrifice(&Filter::YOUR_CREATURE),
                effect: &Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Always,
                    once: true,
                    condition: None,
                    targets: Some(TargetReq::one(TargetSpec::AnyTarget)),
                    remember: TriggerRemember::None,
                    effects: &[Effect::DealDamage {
                        amount: Amount::Fixed(3),
                        target: TargetSpec::AnyTarget
                    }]
                }
            }]
        ),
        chapter!(
            2,
            &[Effect::DiscardForPlayers {
                who: PlayerRel::EachPlayer,
                count: 1
            }]
        ),
        chapter!(
            3,
            &[Effect::CaptureAffected {
                first: &[Effect::GraveyardToBattlefield {
                    target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                    owner_control: false,
                    counters: None
                }],
                then: &[
                    Effect::AddCounterFilter {
                        filter: &Filter::IsRemembered,
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(1)
                    },
                    Effect::ModifyFilter {
                        filter: &Filter::IsRemembered,
                        controlled_by: None,
                        modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                        duration: Duration::UntilYourNextTurn
                    },
                ]
            }],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You
            )))
        ),
    ],
);
