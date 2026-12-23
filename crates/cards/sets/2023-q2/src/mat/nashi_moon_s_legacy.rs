//! Nashi, Moon's Legacy — {B}{G}{U} — Legendary Creature — Rat Shaman
//! Oracle: Menace, ward {1}
//! Oracle: Whenever Nashi attacks, exile up to one target legendary or Rat card from your graveyard and copy it. You may cast the copy. (You still pay its costs. A copy of a permanent spell becomes a token.)
//! Set: MAT #39 — March of the Machine: The Aftermath | Scryfall ID: 8ebd7ce4-550d-41ab-8559-97efb234a0a1 | Oracle ID: ffa6c14e-3d8e-47a2-b102-d37538d60ef6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static LEGENDARY_OR_RAT: Filter = Filter::Or(&[
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::HasSubtype(subtypes::creature::RAT),
]);

const COPIED: TargetSpec = TargetSpec::CardInGraveyard(&LEGENDARY_OR_RAT, PlayerRel::You);

card!(
    index = index::NASHI_MOON_S_LEGACY,
    oracle_id = "ffa6c14e-3d8e-47a2-b102-d37538d60ef6",
    scryfall_id = "8ebd7ce4-550d-41ab-8559-97efb234a0a1",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Nashi, Moon's Legacy",
        mana_cost = mana!("{B}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::RAT, subtypes::creature::SHAMAN],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 1 },
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::CaptureAffected {
                first: &[Effect::exile(COPIED)],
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
            targets = Some(TargetReq::up_to_one(COPIED))
        ),
    ],
);
