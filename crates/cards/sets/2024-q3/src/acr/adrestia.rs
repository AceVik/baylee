//! Adrestia — {3} — Legendary Artifact — Vehicle
//! Oracle: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Oracle: Whenever Adrestia attacks, if an Assassin crewed it this turn, draw a card. Adrestia becomes an Assassin in addition to its other types until end of turn.
//! Oracle: Crew 1
//! Set: ACR #68 — Assassin's Creed | Scryfall ID: b3d878fc-cc21-407f-b3cc-95bf2d717a80 | Oracle ID: 94779ca4-c202-4163-9c77-1036921a34bc
// IMPLEMENTED — "An Assassin" is a permanent on the battlefield (CR 109.2): one that crewed it
// and has left does not count.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ASSASSIN_CREW: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ASSASSIN),
    Filter::TappedToPayForSourceThisTurn,
]);

card!(
    index = index::ADRESTIA,
    oracle_id = "94779ca4-c202-4163-9c77-1036921a34bc",
    scryfall_id = "b3d878fc-cc21-407f-b3cc-95bf2d717a80",
    coverage = Coverage::Implemented,
    keywords = KeywordSet::ISLANDWALK,
    faces = &[face!(
        name = "Adrestia",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[
        crew!(1),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::draw(1),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::ASSASSIN),
                    Duration::UntilEndOfTurn
                )
            ],
            condition = Some(Condition::BattlefieldCount(&ASSASSIN_CREW, 1))
        ),
    ],
);
