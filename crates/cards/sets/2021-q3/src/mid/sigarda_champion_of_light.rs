//! Sigarda, Champion of Light — {1}{G}{W}{W} — Legendary Creature — Angel
//! Oracle: Flying, trample
//! Oracle: Humans you control get +1/+1.
//! Oracle: Coven — Whenever Sigarda attacks, if you control three or more creatures with different powers, look at the top five cards of your library. You may reveal a Human creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! Set: MID #240 — Innistrad: Midnight Hunt | Scryfall ID: 5c6cf357-c231-4512-aa9a-ab4a60007136 | Oracle ID: 24919141-82d2-42ad-963c-e53511a868b3
// IMPLEMENTED — hand-authored: the card script leaves out "in a random order".

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DIG1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
]);

card!(
    index = index::SIGARDA_CHAMPION_OF_LIGHT,
    oracle_id = "24919141-82d2-42ad-963c-e53511a868b3",
    scryfall_id = "5c6cf357-c231-4512-aa9a-ab4a60007136",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::TRAMPLE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sigarda, Champion of Light",
        mana_cost = mana!("{1}{G}{W}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ANGEL],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::HUMAN),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::LookAtTopFind {
                found: Find::HAND,
                count: 5,
                filter: &DIG1,
                random: true
            }],
            condition = Some(Condition::AmountAtLeast(
                Amount::DistinctPowersAmong(&Filter::YOUR_CREATURE),
                3
            ))
        ),
    ],
);
