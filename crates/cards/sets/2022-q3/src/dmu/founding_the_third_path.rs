//! Founding the Third Path — {1}{U} — Enchantment — Saga
//! Oracle: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
//! Oracle: I — You may cast an instant or sorcery spell with mana value 1 or 2 from your hand without paying its mana cost.
//! Oracle: II — Target player mills four cards.
//! Oracle: III — Exile target instant or sorcery card from your graveyard. Copy it. You may cast the copy.
//! Set: DMU #50 — Dominaria United | Scryfall ID: 2d841faa-9e0b-45ff-9dfd-f8a169d9af76 | Oracle ID: 0eff910a-712d-4652-8b3b-9eddf63eb891
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SMALL_SPELL: Filter = Filter::And(&[
    Filter::INSTANT_OR_SORCERY,
    Filter::CmcAtLeast(1),
    Filter::CmcAtMost(2),
]);

const PATH: TargetSpec = TargetSpec::CardInGraveyard(&Filter::INSTANT_OR_SORCERY, PlayerRel::You);

card!(
    index = index::FOUNDING_THE_THIRD_PATH,
    oracle_id = "0eff910a-712d-4652-8b3b-9eddf63eb891",
    scryfall_id = "2d841faa-9e0b-45ff-9dfd-f8a169d9af76",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::READ_AHEAD,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Founding the Third Path",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[Effect::Play {
                source: PlaySource::Zone {
                    zone: ZoneRef::Hand,
                    owner: PlayerRel::You
                },
                filter: &SMALL_SPELL,
                controller: PlayerRel::You,
                count: PlayCount::One,
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: false,
                optional: true
            }]
        ),
        chapter!(
            2,
            &[Effect::Mill {
                amount: Amount::Fixed(4),
                target: PlayerRel::Chosen
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        chapter!(
            3,
            &[Effect::CaptureAffected {
                first: &[Effect::exile(PATH)],
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[Effect::Play {
                        source: PlaySource::Subject(TargetSpec::EventObject),
                        filter: &Filter::Any,
                        controller: PlayerRel::You,
                        count: PlayCount::One,
                        cost: PlayCostMode::Normal,
                        cast_only: true,
                        copy: true,
                        exile_instead_of_graveyard: false,
                        optional: true
                    }]
                }]
            }],
            targets = Some(TargetReq::one(PATH))
        ),
    ],
);
