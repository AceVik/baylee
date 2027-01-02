//! The Ur-Sphinx — {6}{W}{U}{B} — Legendary Creature — Sphinx Avatar
//! Oracle: Eminence — As long as The Ur-Sphinx is in the command zone or on the battlefield, other Sphinx spells you cast cost {1} less to cast.
//! Oracle: Flying
//! Oracle: Whenever one or more Sphinxes you control attack, each player mills that many cards. For each player, you may cast a card that player milled this way without paying its mana cost.
//! Set: FRC #12 — Reality Fracture Commander | Scryfall ID: d9e9d9a8-86c2-4e58-b818-466247725259 | Oracle ID: 4a3fdb8e-4699-4bd9-84e6-3cc7fea0e1ef
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPHINX_YOU_CONTROL: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SPHINX),
    Filter::ControlledByYou,
]);

/// Each player mills cards of their own library, so whose card it is says who
/// milled it. A card sent to exile instead is still one milled this way
/// (CR 701.17c).
static MILLED_BY_THAT_PLAYER: Filter = Filter::And(&[
    Filter::OwnedBy(PlayerRel::EventPlayer),
    Filter::Or(&[
        Filter::InZone(ZoneRef::Graveyard),
        Filter::InZone(ZoneRef::Exile),
    ]),
]);

card!(
    index = index::THE_UR_SPHINX,
    oracle_id = "4a3fdb8e-4699-4bd9-84e6-3cc7fea0e1ef",
    scryfall_id = "d9e9d9a8-86c2-4e58-b818-466247725259",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Ur-Sphinx",
        mana_cost = mana!("{6}{W}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SPHINX, subtypes::creature::AVATAR],
        power = Some(10),
        toughness = Some(10),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SPHINX),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::SpellsCostLess(1),
            zone = ZoneRef::BattlefieldOrCommand
        ),
        triggered!(
            Trigger::OneOrMoreAttack(&SPHINX_YOU_CONTROL),
            &[Effect::CaptureAffected {
                first: &[Effect::Mill {
                    amount: Amount::EventAmount,
                    target: PlayerRel::EachPlayer
                }],
                then: &[Effect::ForEachPlayer {
                    players: PlayerRel::EachPlayer,
                    effects: &[Effect::Play {
                        source: PlaySource::Remembered,
                        filter: &MILLED_BY_THAT_PLAYER,
                        controller: PlayerRel::You,
                        count: PlayCount::One,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: false,
                        exile_instead_of_graveyard: false,
                        optional: true
                    }]
                }]
            }]
        ),
    ],
);
