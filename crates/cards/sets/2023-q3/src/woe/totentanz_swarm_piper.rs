//! Totentanz, Swarm Piper — {1}{B}{R} — Legendary Creature — Human Warlock Bard
//! Oracle: Whenever Totentanz or another nontoken creature you control dies, create a 1/1 black Rat creature token with "This token can't block."
//! Oracle: {1}{B}: Target attacking Rat you control gains deathtouch until end of turn.
//! Set: WOE #216 — Wilds of Eldraine | Scryfall ID: 1422d6db-fe5b-4a89-951a-fbd7985a29fc | Oracle ID: cfa46f8f-b3ec-4ee0-acdd-622f3177e02a
// IMPLEMENTED — hand-authored: the card script leaves out "you control" for the
// attacking Rat.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[
        Filter::CREATURE,
        Filter::Another,
        Filter::Not(&Filter::IsToken),
        Filter::ControlledByYou,
    ]),
]);

static TARGET2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::RAT),
    Filter::Attacking,
    Filter::ControlledByYou,
]);

card!(
    index = index::TOTENTANZ_SWARM_PIPER,
    oracle_id = "cfa46f8f-b3ec-4ee0-acdd-622f3177e02a",
    scryfall_id = "1422d6db-fe5b-4a89-951a-fbd7985a29fc",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Totentanz, Swarm Piper",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::WARLOCK,
            subtypes::creature::BARD
        ],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&TRIGGER1),
            &[Effect::CreateToken {
                token: &generated_tokens::RAT_1_1_BLACK_AA6F088A4
            }]
        ),
        activated!(
            cost!("{1}{B}"),
            &[Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::DEATHTOUCH,
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&TARGET2))
        ),
    ],
);
