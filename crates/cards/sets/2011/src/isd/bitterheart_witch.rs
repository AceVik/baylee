//! Bitterheart Witch — {4}{B} — Creature — Human Shaman
//! Oracle: Deathtouch
//! Oracle: When this creature dies, you may search your library for a Curse card, put it onto the battlefield attached to target player, then shuffle.
//! Set: ISD #88 — Innistrad | Scryfall ID: cf2ff2b4-8f40-42c0-af3c-b55bfa8839be | Oracle ID: 67466d56-9f28-4bbe-ae54-6fd834581e77
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BITTERHEART_WITCH,
    oracle_id = "67466d56-9f28-4bbe-ae54-6fd834581e77",
    scryfall_id = "cf2ff2b4-8f40-42c0-af3c-b55bfa8839be",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::DEATHTOUCH,
    faces = &[face!(
        name = "Bitterheart Witch",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::MayDo {
            effects: &[Effect::CaptureAffected {
                first: &[Effect::SearchAndReveal {
                    library: PlayerRel::You,
                    graveyard: false,
                    filter: &Filter::HasSubtype(subtypes::enchantment::CURSE),
                    count: SearchCount::Of(1),
                    distinct: SearchDistinct::Nothing,
                    reveal: false
                }],
                then: &[
                    Effect::PutOntoBattlefieldAttached {
                        subject: DefinedObjects::Remembered,
                        host: AttachHost::Spec(TargetSpec::AnyPlayer),
                        owner_control: false,
                        tapped: false
                    },
                    Effect::ShuffleLibrary {
                        who: PlayerRel::You
                    }
                ]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
