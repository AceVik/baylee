//! Shanid, Sleepers' Scourge — {1}{R}{W}{B} — Legendary Creature — Human Knight
//! Oracle: Menace
//! Oracle: Other legendary creatures you control have menace.
//! Oracle: Whenever you play a legendary land or cast a legendary spell, you draw a card and you lose 1 life.
//! Set: DMC #4 — Dominaria United Commander | Scryfall ID: 1b0fb859-055d-4aa1-814c-0894cd2ccd4a | Oracle ID: 70e03c58-194f-443d-ab64-646dd14d2f53
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_LEGENDS: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::ControlledByYou,
    Filter::Another,
]);
static YOUR_LEGENDARY_SPELL: Filter = Filter::And(&[
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::ControlledByYou,
]);

card!(
    index = index::SHANID_SLEEPERS_SCOURGE,
    oracle_id = "70e03c58-194f-443d-ab64-646dd14d2f53",
    scryfall_id = "1b0fb859-055d-4aa1-814c-0894cd2ccd4a",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shanid, Sleepers' Scourge",
        mana_cost = mana!("{1}{R}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(OTHER_LEGENDS, Modifier::AddKeyword(KeywordSet::MENACE)),
        triggered!(
            Trigger::AnyOf(&[
                Trigger::PlaysMatchingLand {
                    who: PlayerRel::You,
                    filter: &Filter::HasSupertype(SupertypeSet::LEGENDARY)
                },
                Trigger::SpellCast(&YOUR_LEGENDARY_SPELL),
            ]),
            &[
                Effect::draw(1),
                Effect::LoseLife {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::You
                },
            ]
        ),
    ],
);
