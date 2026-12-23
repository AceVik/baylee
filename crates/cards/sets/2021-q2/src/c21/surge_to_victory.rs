//! Surge to Victory — {4}{R}{R} — Sorcery
//! Oracle: Exile target instant or sorcery card from your graveyard. Creatures you control get +X/+0 until end of turn, where X is that card's mana value. Whenever a creature you control deals combat damage to a player this turn, copy the exiled card. You may cast the copy without paying its mana cost.
//! Set: SOC #256 — Secrets of Strixhaven Commander | Scryfall ID: b5345934-60eb-417c-9716-477882c4796d | Oracle ID: 8ea414c1-88cf-46d4-9a54-6dee9847c537
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SURGE_TO_VICTORY,
    oracle_id = "8ea414c1-88cf-46d4-9a54-6dee9847c537",
    scryfall_id = "b5345934-60eb-417c-9716-477882c4796d",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Surge to Victory",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::exile(TargetSpec::CardInGraveyard(
                &Filter::INSTANT_OR_SORCERY,
                PlayerRel::You
            ))],
            then: &[
                Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::RememberedManaValue,
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::OnTrigger {
                        trigger: &Trigger::DealsCombatDamageToPlayer(&Filter::YOUR_CREATURE),
                        watch: TriggerRemember::None,
                        duration: DelayedDuration::ThisTurn
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EachExiledThisWay,
                    effects: &[Effect::Play {
                        source: PlaySource::Subject(TargetSpec::EventObject),
                        filter: &Filter::Any,
                        controller: PlayerRel::You,
                        count: PlayCount::One,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: true,
                        exile_instead_of_graveyard: false,
                        optional: true
                    }]
                }
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::INSTANT_OR_SORCERY,
            PlayerRel::You
        )))
    ),],
);
