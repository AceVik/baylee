//! Padeem, Consul of Innovation — {3}{U} — Legendary Creature — Vedalken Artificer
//! Oracle: Artifacts you control have hexproof. (They can't be the targets of spells or abilities your opponents control.)
//! Oracle: At the beginning of your upkeep, if you control the artifact with the greatest mana value or tied for the greatest mana value, draw a card.
//! Set: CMM #109 — Commander Masters | Scryfall ID: 00a4aef8-64fc-4e9d-adac-ef4c85d40b4a | Oracle ID: 0c7ba712-6a99-4d2f-9242-a2163a11f69c
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

card!(
    index = index::PADEEM_CONSUL_OF_INNOVATION,
    oracle_id = "0c7ba712-6a99-4d2f-9242-a2163a11f69c",
    scryfall_id = "00a4aef8-64fc-4e9d-adac-ef4c85d40b4a",
    faces = &[face!(
        name = "Padeem, Consul of Innovation",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[creature::VEDALKEN, creature::ARTIFICER],
        power = Some(1),
        toughness = Some(4),
    )],
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You,
            },
            &[Effect::draw(1)],
            condition = Some(Condition::All(&[
                // A zero-mana artifact can tie for greatest. An empty board cannot.
                Condition::ControlCount(&Filter::ARTIFACT, 1),
                Condition::AmountCompare {
                    left: &Amount::GreatestManaValueAmong(&Filter::YOUR_ARTIFACT),
                    op: baylee_cards_dsl::AmountCmp::Equal,
                    right: &Amount::GreatestManaValueAmong(&Filter::ARTIFACT),
                },
            ]))
        ),
        static_ability!(
            Filter::YOUR_ARTIFACT,
            Modifier::AddKeyword(KeywordSet::HEXPROOF)
        ),
    ],
);
