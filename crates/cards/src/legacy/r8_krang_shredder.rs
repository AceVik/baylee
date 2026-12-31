//! Krang & Shredder before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KRANG_SHREDDER,
    oracle_id = "2385c8fb-9c38-4ff3-8f61-4e25a8c7d46b",
    scryfall_id = "9b5437e2-e3f4-4c19-a2aa-a75f65a001bb",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Krang & Shredder",
        mana_cost = mana!("{4}{U/B}{U/B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::UTROM,
            subtypes::creature::HUMAN,
            subtypes::creature::NINJA
        ],
        power = Some(6),
        toughness = Some(7),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::RevealUntilMatching {
                player: PlayerRel::Opponent,
                filter: &Filter::NONLAND,
                matched: SearchDest::Exile,
                otherwise: SearchDest::Exile
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::RevealUntilMatching {
                player: PlayerRel::Opponent,
                filter: &Filter::NONLAND,
                matched: SearchDest::Exile,
                otherwise: SearchDest::Exile
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::Play {
                source: PlaySource::LinkedExile,
                filter: &Filter::NONLAND,
                controller: PlayerRel::You,
                count: PlayCount::One,
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: false,
                copy: false,
                exile_instead_of_graveyard: false,
                optional: true
            }],
            condition = Some(Condition::Revolt)
        ),
    ],
);
