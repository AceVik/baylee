//! Wild Evocation — {5}{R} — Enchantment
//! Oracle: At the beginning of each player's upkeep, that player reveals a card at random from their hand. If it's a land card, the player puts it onto the battlefield. Otherwise, the player casts it without paying its mana cost if able.
//! Set: M11 #160 — Magic 2011 | Scryfall ID: b39aea56-5c56-4241-81c9-928c3253d7c9 | Oracle ID: 9cf1af53-ab9f-4cce-bdb5-2c13b805523d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::WILD_EVOCATION,
    oracle_id = "9cf1af53-ab9f-4cce-bdb5-2c13b805523d",
    scryfall_id = "b39aea56-5c56-4241-81c9-928c3253d7c9",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wild Evocation",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::EachPlayer
        },
        &[Effect::CaptureAffected {
            first: &[Effect::RevealRandomFromHand {
                who: PlayerRel::ActivePlayer,
                count: Amount::Fixed(1)
            }],
            then: &[
                Effect::ForEachRemembered {
                    filter: &Filter::LAND,
                    effects: &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Hand),
                        blink: false,
                        owner_control: true,
                        tapped: false,
                        face: None,
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }]
                },
                Effect::ForEachRemembered {
                    filter: &Filter::NONLAND,
                    effects: &[Effect::Play {
                        source: PlaySource::Subject(TargetSpec::EventObject),
                        filter: &Filter::Any,
                        controller: PlayerRel::ActivePlayer,
                        count: PlayCount::One,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: false,
                        exile_instead_of_graveyard: false,
                        optional: false
                    }]
                }
            ]
        }]
    ),],
);
