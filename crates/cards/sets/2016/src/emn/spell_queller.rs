//! Spell Queller — {1}{W}{U} — Creature — Spirit
//! Oracle: Flash
//! Oracle: Flying
//! Oracle: When this creature enters, exile target spell with mana value 4 or less.
//! Oracle: When this creature leaves the battlefield, the exiled card's owner may cast that card without paying its mana cost.
//! Set: INR #248 — Innistrad Remastered | Scryfall ID: a9364b43-ab2e-4433-91e8-88a0d5d5965c | Oracle ID: 135135f2-1643-40db-91f2-bb7b956d212c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SMALL_SPELL: Filter = Filter::CmcAtMost(4);

card!(
    index = index::SPELL_QUELLER,
    oracle_id = "135135f2-1643-40db-91f2-bb7b956d212c",
    scryfall_id = "a9364b43-ab2e-4433-91e8-88a0d5d5965c",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    keywords = KeywordSet::FLASH.union(KeywordSet::FLYING),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Spell Queller",
        mana_cost = mana!("{1}{W}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::ExileLinked {
                target: TargetSpec::Spell(&SMALL_SPELL),
                until: None
            }],
            targets = Some(TargetReq::one(TargetSpec::Spell(&SMALL_SPELL)))
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::RepeatEachObject {
                zone: ZoneSel::LinkedExile,
                filter: &Filter::Any,
                only_found: false,
                then: &[Effect::Play {
                    source: PlaySource::Subject(TargetSpec::EventObject),
                    filter: &Filter::Any,
                    controller: PlayerRel::OwnerOfEvent,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }]
            }]
        ),
    ],
);
