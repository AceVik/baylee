//! Avalanche of Sector 7 — {2}{R} — Legendary Creature — Human Rebel
//! Oracle: Menace
//! Oracle: Avalanche of Sector 7's power is equal to the number of artifacts your opponents control.
//! Oracle: Whenever an opponent activates an ability of an artifact they control, Avalanche of Sector 7 deals 1 damage to that player.
//! Set: FIC #53 — Final Fantasy Commander | Scryfall ID: 20a87dbc-5deb-42ae-9097-806e9a27466f | Oracle ID: 4eb1414c-ba12-4bae-b410-79d51925d6fa
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OPPONENTS_ARTIFACT: Filter = Filter::And(&[Filter::ARTIFACT, Filter::ControlledByOpponent]);

card!(
    index = index::AVALANCHE_OF_SECTOR_7,
    oracle_id = "4eb1414c-ba12-4bae-b410-79d51925d6fa",
    scryfall_id = "20a87dbc-5deb-42ae-9097-806e9a27466f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Avalanche of Sector 7",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::REBEL],
        power = Some(0),
        toughness = Some(3)
    )],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPTSeparate {
                power: PtCount::OnBattlefield(&OPPONENTS_ARTIFACT),
                toughness: PtCount::Fixed(3)
            }
        ),
        triggered!(
            Trigger::AbilityActivated {
                filter: &OPPONENTS_ARTIFACT,
                who: PlayerRel::Opponent,
                tap_cost: None,
                mana_ability: None
            },
            &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Player(PlayerRel::EventPlayer)
            }]
        )
    ],
);
